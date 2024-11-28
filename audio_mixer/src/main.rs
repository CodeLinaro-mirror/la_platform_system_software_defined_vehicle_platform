// Copyright 2024 Google LLC

//! A simple audio mixer that pulls audio from multiple PCM devices using tinyalsa over FFI,
//! combines them and writes the result out to another PCM device.

use anyhow::{Context, Result};
use clap::Parser;
use log::{error, info};
use std::os::fd::BorrowedFd;
use std::path::PathBuf;
use std::time::Duration;

mod ring_buffer;
mod tinyalsa;

use ring_buffer::RingBuffer;
use tinyalsa::{round_down_to_multiple_of, FrameCount, Pcm, PcmConfig, PcmFlags};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(transparent)]
struct MonoFrame {
    samples: [i16; 1],
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(transparent)]
struct StereoFrame {
    samples: [i16; 2],
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(transparent)]
struct SurroundFrame {
    samples: [i16; 6],
}

/// A single audio frame, containing a fixed number of samples.
///
/// Only [i16] samples are supported.
trait Frame: Sized + Clone + Copy + PartialEq + Eq {
    fn zero() -> Self;
    fn to_mono(self) -> MonoFrame;
    fn to_stereo(self) -> StereoFrame;
    fn to_surround(self) -> SurroundFrame;
    fn mix_with(self, other: impl Frame) -> Self;
}

impl Frame for MonoFrame {
    fn zero() -> Self {
        Self { samples: [0i16; 1] }
    }

    fn to_mono(self) -> MonoFrame {
        self
    }

    fn to_stereo(self) -> StereoFrame {
        StereoFrame { samples: [self.samples[0]; 2] }
    }

    fn to_surround(self) -> SurroundFrame {
        SurroundFrame { samples: [self.samples[0]; 6] }
    }

    fn mix_with(self, other: impl Frame) -> Self {
        let other = other.to_mono();
        Self { samples: [self.samples[0].saturating_add(other.samples[0])] }
    }
}

impl Frame for StereoFrame {
    fn zero() -> Self {
        Self { samples: [0i16; 2] }
    }

    fn to_mono(self) -> MonoFrame {
        MonoFrame { samples: [self.samples[0].saturating_add(self.samples[1])] }
    }

    fn to_stereo(self) -> StereoFrame {
        self
    }

    fn to_surround(self) -> SurroundFrame {
        // Assumes frame layout:
        // [front_left,
        //  front_right,
        //  center_left,
        //  center_right,
        //  rear_left,
        //  rear_right]
        let mut surround = SurroundFrame::zero();
        surround.samples[0] = self.samples[0];
        surround.samples[2] = self.samples[0];
        surround.samples[4] = self.samples[0];
        surround.samples[1] = self.samples[1];
        surround.samples[3] = self.samples[1];
        surround.samples[5] = self.samples[1];
        surround
    }

    fn mix_with(self, other: impl Frame) -> Self {
        let other = other.to_stereo();
        Self {
            samples: [
                self.samples[0].saturating_add(other.samples[0]),
                self.samples[1].saturating_add(other.samples[1]),
            ],
        }
    }
}

impl Frame for SurroundFrame {
    fn zero() -> Self {
        Self { samples: [0i16; 6] }
    }

    fn to_mono(self) -> MonoFrame {
        MonoFrame { samples: [self.samples.into_iter().fold(0, |a, b| a.saturating_add(b))] }
    }

    fn to_stereo(self) -> StereoFrame {
        // Assumes frame layout:
        // [front_left,
        //  front_right,
        //  center_left,
        //  center_right,
        //  rear_left,
        //  rear_right]
        StereoFrame {
            samples: [
                self.samples[0].saturating_add(self.samples[2]).saturating_add(self.samples[4]),
                self.samples[1].saturating_add(self.samples[3]).saturating_add(self.samples[5]),
            ],
        }
    }

    fn to_surround(self) -> SurroundFrame {
        self
    }

    fn mix_with(self, other: impl Frame) -> Self {
        let other = other.to_surround();
        Self {
            samples: [
                self.samples[0].saturating_add(other.samples[0]),
                self.samples[1].saturating_add(other.samples[1]),
                self.samples[2].saturating_add(other.samples[2]),
                self.samples[3].saturating_add(other.samples[3]),
                self.samples[4].saturating_add(other.samples[4]),
                self.samples[5].saturating_add(other.samples[5]),
            ],
        }
    }
}

trait AsBytes {
    fn as_bytes(&self) -> &[u8];
    fn as_bytes_mut(&mut self) -> &mut [u8];
}

trait AsFrames {
    fn as_frames<F: Frame>(&self) -> &[F];
}

impl AsFrames for [u8] {
    fn as_frames<F: Frame>(&self) -> &[F] {
        let ptr = self.as_ptr() as *const F;
        let size = std::mem::size_of_val(self);
        let element_size = std::mem::size_of::<F>();

        assert!(ptr.is_aligned());
        assert!(size % element_size == 0);

        // SAFETY:
        // * ptr is correctly aligned.
        // * slice size is a multiple of element_size.
        // * Frame layout is the same as [i16; 2] due to repr(transparent)
        unsafe { std::slice::from_raw_parts(ptr, size / element_size) }
    }
}

impl<F: Frame> AsBytes for [F] {
    fn as_bytes(&self) -> &[u8] {
        let size = std::mem::size_of_val(self);
        // SAFETY: u8 pointer is always aligned.
        unsafe { std::slice::from_raw_parts(self.as_ptr() as *const _, size) }
    }

    fn as_bytes_mut(&mut self) -> &mut [u8] {
        let size = std::mem::size_of_val(self);
        // SAFETY: u8 pointer is always aligned.
        unsafe { std::slice::from_raw_parts_mut(self.as_ptr() as *mut _, size) }
    }
}

/// A single audio input to the mixer.
///
/// The user is responsible for polling [MixerInput::fd()], reading the data from
/// [MixerInput::pcm()] when the file descriptor becomes readable and putting it in
/// [MixerInput::buffer_mut()].
trait MixerInput {
    /// File descriptor associated with the mixer input. Can be poll()-ed to get a notification
    /// when audio data is available.
    fn fd(&self) -> BorrowedFd<'_>;

    /// PCM config of this particular input, containing description of the byte format of audio
    /// data returned from this input.
    fn config(&self) -> &PcmConfig;

    /// An internal buffer containing data read from this input.
    fn buffer(&self) -> &RingBuffer;

    /// A mutable reference to the internal buffer. Note that reading from the buffer requires
    /// marking returned data as read, so both reads and writes need &mut.
    fn buffer_mut(&mut self) -> &mut RingBuffer;

    /// PCM accessor for this mixer input.
    fn pcm(&mut self) -> &mut Pcm;

    /// Number of frames available to read from self.buffer().
    fn buffer_len_in_frames(&self) -> usize {
        self.buffer().len() / self.config().frame_size_bytes()
    }

    /// Maximum number of frames self.buffer() can hold.
    fn buffer_capacity_in_frames(&self) -> usize {
        self.buffer().capacity() / self.config().frame_size_bytes()
    }
}

/// TinyALSA-backed implementation of [MixerInput].
struct AlsaInput {
    pcm: Pcm,
    config: PcmConfig,
    buffer: RingBuffer,
}

impl AlsaInput {
    /// Create a new [AlsaInput] associated with a PCM described by [config], with internal buffer
    /// large enough to hold at least [buffer_duration] worth of audio data.
    fn new(dev: PcmDevice, buffer_duration: Duration) -> Result<Self> {
        let config = dev.to_pcm_config();
        let ring_buffer_size = config.buffer_size_for_duration(buffer_duration);
        let buffer = RingBuffer::with_capacity(ring_buffer_size);
        eprintln!("PCM {}: rate {}, channels {}", &dev.name, config.rate(), config.channels());
        let pcm = Pcm::open_by_name(&dev.name, PcmFlags::In, config)?;
        Ok(AlsaInput { pcm, config, buffer })
    }
}

impl MixerInput for AlsaInput {
    fn fd(&self) -> BorrowedFd<'_> {
        self.pcm.fd()
    }
    fn config(&self) -> &PcmConfig {
        &self.config
    }
    fn buffer(&self) -> &RingBuffer {
        &self.buffer
    }
    fn buffer_mut(&mut self) -> &mut RingBuffer {
        &mut self.buffer
    }
    fn pcm(&mut self) -> &mut Pcm {
        &mut self.pcm
    }
}

struct Mixer<I: MixerInput> {
    inputs: Vec<I>,
    // only stereo is supported as the output
    tmp_buffer: Vec<StereoFrame>,
}

impl<I: MixerInput> Mixer<I> {
    /// Create a new Mixer that pulls audio from [inputs].
    pub fn new(inputs: Vec<I>) -> Result<Self> {
        let max_frames =
            inputs.iter().map(<I as MixerInput>::buffer_capacity_in_frames).max().unwrap_or(0);
        let tmp_buffer = vec![StereoFrame::zero(); max_frames];

        Ok(Self { inputs, tmp_buffer })
    }

    /// Wait until more data becomes available on any input and read it.
    pub fn poll_inputs(&mut self) -> Result<()> {
        use rustix::event::{poll, PollFd, PollFlags};

        let fds: Vec<_> = self.inputs.iter().map(|input| input.fd()).collect();
        let mut pollfds: Vec<_> = fds.iter().map(|fd| PollFd::new(fd, PollFlags::IN)).collect();
        poll(pollfds.as_mut(), -1).context("poll failed")?;

        let ready: Vec<_> = pollfds
            .iter()
            .enumerate()
            .filter_map(
                |(idx, pollfd)| {
                    if pollfd.revents().contains(PollFlags::IN) {
                        Some(idx)
                    } else {
                        None
                    }
                },
            )
            .collect();

        for idx in ready {
            let input = &mut self.inputs[idx];
            let read = input
                .pcm()
                .read(self.tmp_buffer.as_mut_slice().as_bytes_mut())
                .context("failed to read input PCM buffer")?;
            input.buffer_mut().write(read);
        }

        Ok(())
    }

    /// Mix all the inputs and return a buffer that contains the result.
    pub fn mix(&mut self) -> Result<&[u8]> {
        let max_available_frames =
            self.inputs.iter().map(<I as MixerInput>::buffer_len_in_frames).max().unwrap_or(0);

        let scratch = &mut self.tmp_buffer[..max_available_frames];
        scratch.fill(StereoFrame::zero());
        for input in self.inputs.iter_mut() {
            let channels = input.config().channels();
            let to_read = max_available_frames * input.config().frame_size_bytes();
            let avail = input.buffer_mut().read_at_most(to_read);
            match channels {
                1 => {
                    let frames = avail.as_frames::<MonoFrame>();
                    for (output, input) in scratch.iter_mut().zip(frames) {
                        *output = output.mix_with(input.to_stereo());
                    }
                }
                2 => {
                    let frames = avail.as_frames::<StereoFrame>();
                    for (output, input) in scratch.iter_mut().zip(frames) {
                        *output = output.mix_with(*input);
                    }
                }
                6 => {
                    let frames = avail.as_frames::<SurroundFrame>();
                    for (output, input) in scratch.iter_mut().zip(frames) {
                        *output = output.mix_with(input.to_stereo());
                    }
                }
                channels => todo!("unsupported channel count: {}", channels),
            };
        }

        Ok(scratch.as_bytes())
    }
}

#[cfg(test)]
mod test {
    use super::{AsBytes, Frame, MixerInput, Pcm, PcmConfig, RingBuffer};
    use std::os::fd::BorrowedFd;
    use std::time::Duration;

    pub(crate) struct TestInput {
        pub(crate) config: PcmConfig,
        pub(crate) buffer: RingBuffer,
    }

    impl TestInput {
        pub(crate) fn new(config: PcmConfig, contents: &[impl Frame]) -> Self {
            let test_duration = Duration::from_millis(20);
            let buffer_size = config.buffer_size_for_duration(test_duration);
            let mut buffer = RingBuffer::with_capacity(buffer_size);
            let contents_bytes = contents.as_bytes();
            assert_eq!(buffer.write(contents_bytes), contents_bytes.len());
            Self { config, buffer }
        }
    }

    impl MixerInput for TestInput {
        fn fd(&self) -> BorrowedFd<'_> {
            unimplemented!()
        }
        fn config(&self) -> &PcmConfig {
            &self.config
        }
        fn buffer(&self) -> &RingBuffer {
            &self.buffer
        }
        fn buffer_mut(&mut self) -> &mut RingBuffer {
            &mut self.buffer
        }
        fn pcm(&mut self) -> &mut Pcm {
            unimplemented!()
        }
    }
}

#[test]
fn test_mix_mono() {
    use test::TestInput;

    let config = PcmConfig::default().with_channels(1);
    let inputs = vec![
        TestInput::new(
            config,
            &[MonoFrame { samples: [1] }, MonoFrame { samples: [2] }, MonoFrame { samples: [3] }],
        ),
        TestInput::new(
            config,
            &[
                MonoFrame { samples: [10] },
                MonoFrame { samples: [20] },
                MonoFrame { samples: [30] },
            ],
        ),
        TestInput::new(
            config,
            &[
                MonoFrame { samples: [100] },
                MonoFrame { samples: [200] },
                MonoFrame { samples: [300] },
            ],
        ),
    ];
    let mut mixer = Mixer::new(inputs).expect("failed to create mixer");

    let result = mixer.mix().expect("failed to mix");
    let frames = result.as_frames::<StereoFrame>();

    assert_eq!(result.len(), 3 * std::mem::size_of::<StereoFrame>());
    assert_eq!(frames.len(), 3);
    assert_eq!(
        frames,
        [
            StereoFrame { samples: [111, 111] },
            StereoFrame { samples: [222, 222] },
            StereoFrame { samples: [333, 333] },
        ]
    );
}

#[test]
fn test_mix_stereo() {
    use test::TestInput;

    let config = PcmConfig::default().with_channels(2);
    let inputs = vec![
        TestInput::new(
            config,
            &[
                StereoFrame { samples: [1, 4] },
                StereoFrame { samples: [2, 5] },
                StereoFrame { samples: [3, 6] },
            ],
        ),
        TestInput::new(
            config,
            &[
                StereoFrame { samples: [10, 40] },
                StereoFrame { samples: [20, 50] },
                StereoFrame { samples: [30, 60] },
            ],
        ),
        TestInput::new(
            config,
            &[
                StereoFrame { samples: [100, 400] },
                StereoFrame { samples: [200, 500] },
                StereoFrame { samples: [300, 600] },
            ],
        ),
    ];
    let mut mixer = Mixer::new(inputs).expect("failed to create mixer");

    let result = mixer.mix().expect("failed to mix");
    let frames = result.as_frames::<StereoFrame>();

    assert_eq!(result.len(), 3 * std::mem::size_of::<StereoFrame>());
    assert_eq!(frames.len(), 3);
    assert_eq!(
        frames,
        [
            StereoFrame { samples: [111, 444] },
            StereoFrame { samples: [222, 555] },
            StereoFrame { samples: [333, 666] },
        ]
    );
}

#[test]
fn test_mix_surround() {
    use test::TestInput;

    let config = PcmConfig::default().with_channels(6);
    let inputs = vec![
        TestInput::new(
            config,
            &[
                SurroundFrame { samples: [1, -1, 4, -4, 7, -7] },
                SurroundFrame { samples: [2, -2, 5, -5, 8, -8] },
                SurroundFrame { samples: [3, -3, 6, -6, 9, -9] },
            ],
        ),
        TestInput::new(
            config,
            &[
                SurroundFrame { samples: [10, -10, 40, -40, 70, -70] },
                SurroundFrame { samples: [20, -20, 50, -50, 80, -80] },
                SurroundFrame { samples: [30, -30, 60, -60, 90, -90] },
            ],
        ),
        TestInput::new(
            config,
            &[
                SurroundFrame { samples: [100, -100, 400, -400, 700, -700] },
                SurroundFrame { samples: [200, -200, 500, -500, 800, -800] },
                SurroundFrame { samples: [300, -300, 600, -600, 900, -900] },
            ],
        ),
    ];
    let mut mixer = Mixer::new(inputs).expect("failed to create mixer");

    let result = mixer.mix().expect("failed to mix");
    let frames = result.as_frames::<StereoFrame>();

    assert_eq!(result.len(), 3 * std::mem::size_of::<StereoFrame>());
    assert_eq!(frames.len(), 3);
    // Downmixing 6-channel audio should group odd/even channels
    assert_eq!(
        frames,
        [
            StereoFrame { samples: [111 + 444 + 777, -111 - 444 - 777] },
            StereoFrame { samples: [222 + 555 + 888, -222 - 555 - 888] },
            StereoFrame { samples: [333 + 666 + 999, -333 - 666 - 999] },
        ]
    );
}

#[test]
fn test_mix_varied() {
    use test::TestInput;

    let inputs = vec![
        TestInput::new(
            PcmConfig::default().with_channels(1),
            &[MonoFrame { samples: [1] }, MonoFrame { samples: [2] }, MonoFrame { samples: [3] }],
        ),
        TestInput::new(
            PcmConfig::default().with_channels(2),
            &[
                StereoFrame { samples: [10, 40] },
                StereoFrame { samples: [20, 50] },
                StereoFrame { samples: [30, 60] },
            ],
        ),
        TestInput::new(
            PcmConfig::default().with_channels(6),
            &[
                SurroundFrame { samples: [100, -100, 400, -400, 700, -700] },
                SurroundFrame { samples: [200, -200, 500, -500, 800, -800] },
                SurroundFrame { samples: [300, -300, 600, -600, 900, -900] },
            ],
        ),
    ];
    let mut mixer = Mixer::new(inputs).expect("failed to create mixer");

    let result = mixer.mix().expect("failed to mix");
    let frames = result.as_frames::<StereoFrame>();

    assert_eq!(result.len(), 3 * std::mem::size_of::<StereoFrame>());
    assert_eq!(frames.len(), 3);
    assert_eq!(
        frames,
        [
            // Mono channel duplicated to both output channels.
            // Surround channels grouped by even/odd.
            StereoFrame { samples: [1 + 10 + 100 + 400 + 700, 1 + 40 - 100 - 400 - 700] },
            StereoFrame { samples: [2 + 20 + 200 + 500 + 800, 2 + 50 - 200 - 500 - 800] },
            StereoFrame { samples: [3 + 30 + 300 + 600 + 900, 3 + 60 - 300 - 600 - 900] },
        ]
    );
}

#[test]
fn test_mix_mono_with_saturation() {
    use test::TestInput;

    let config = PcmConfig::default().with_channels(1);
    let inputs = vec![
        TestInput::new(
            config,
            &[
                MonoFrame { samples: [0] },
                MonoFrame { samples: [i16::MIN] },
                MonoFrame { samples: [i16::MAX] },
            ],
        ),
        TestInput::new(
            config,
            &[MonoFrame { samples: [0] }, MonoFrame { samples: [-1] }, MonoFrame { samples: [1] }],
        ),
    ];
    let mut mixer = Mixer::new(inputs).expect("failed to create mixer");

    let result = mixer.mix().expect("failed to mix");
    let frames = result.as_frames::<StereoFrame>();

    assert_eq!(result.len(), 3 * std::mem::size_of::<StereoFrame>());
    assert_eq!(frames.len(), 3);
    assert_eq!(
        frames,
        [
            StereoFrame { samples: [0, 0] },
            StereoFrame { samples: [i16::MIN, i16::MIN] },
            StereoFrame { samples: [i16::MAX, i16::MAX] },
        ]
    );
}

#[derive(serde::Deserialize, serde::Serialize, Clone)]
struct PcmDevice {
    name: String,
    rate: Option<u32>,
    channels: Option<u32>,
}

impl Default for PcmDevice {
    fn default() -> Self {
        Self { name: "hw:0,0".to_owned(), rate: None, channels: None }
    }
}

impl PcmDevice {
    fn to_pcm_config(&self) -> tinyalsa::PcmConfig {
        let mut config = tinyalsa::PcmConfig::default();
        if let Some(rate) = self.rate {
            config = config.with_rate(FrameCount::from(rate));
        }
        if let Some(channels) = self.channels {
            config = config.with_channels(channels);
        }
        config
    }
}

#[derive(serde::Deserialize, serde::Serialize)]
struct Config {
    inputs: Vec<PcmDevice>,
    output: PcmDevice,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            inputs: ["hw:1,0", "hw:1,1", "hw:2,0", "hw:2,1", "hw:3,0", "hw:3,1"]
                .into_iter()
                .map(|name| PcmDevice { name: name.to_owned(), ..Default::default() })
                .collect(),
            output: PcmDevice { name: "hw:0,0".to_owned(), ..Default::default() },
        }
    }
}

#[derive(clap::Parser)]
struct Args {
    #[arg(
        long,
        short = 'c',
        help = "Config file path. Can also be set with ro.boot.sdv.audio_mixer_config property",
        default_value = "/system_ext/etc/sdv_audio_mixer.conf"
    )]
    config: PathBuf,

    #[arg(long, short, help = "Print the effective config to stdout", default_value = "false")]
    print_config: bool,
}

fn get_config() -> Result<Config> {
    let args = Args::try_parse()?;
    let config_path =
        if let Some(path) = rustutils::system_properties::read("ro.boot.sdv.audio_mixer_config")? {
            PathBuf::from(path)
        } else {
            args.config
        };

    info!("loading audio mixer config from path: {}", config_path.display());
    let config = match std::fs::read_to_string(&config_path) {
        Ok(config) => serde_json::from_str(&config)?,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            error!("audio mixer config file not found: {}, using defaults", config_path.display());
            Config::default()
        }
        Err(other_error) => return Err(other_error.into()),
    };

    if args.print_config {
        eprintln!("Using config:");
        eprintln!("{}", serde_json::to_string_pretty(&config)?);
    }

    Ok(config)
}

fn main() -> Result<()> {
    let Config { inputs, output } = get_config()?;
    let buffer_duration = Duration::from_millis(40);

    let inputs = inputs
        .into_iter()
        .map(|dev| AlsaInput::new(dev, buffer_duration))
        .collect::<std::result::Result<Vec<_>, _>>()
        .context("failed to open input PCMs")?;
    let mut mixer = Mixer::new(inputs).context("failed to create mixer")?;

    let output_config: PcmConfig = output.to_pcm_config();
    let mut output_pcm = Pcm::open_by_name(&output.name, PcmFlags::Out, output_config)
        .context("failed to open output PCM")?;
    let mut output_buffer =
        RingBuffer::with_capacity(output_config.buffer_size_for_duration(buffer_duration));

    // make sure to only write in increments of a full period, otherwise we get audible pops
    let period_size_bytes =
        usize::try_from(output_pcm.frames_to_bytes(output_config.period_size())).unwrap();

    loop {
        mixer.poll_inputs()?;
        let mixed = mixer.mix()?;
        output_buffer.write(mixed);

        while output_buffer.len() > period_size_bytes {
            let buf = output_buffer.get();
            let to_write = round_down_to_multiple_of(buf.len(), period_size_bytes);
            let buf = &buf[..to_write];
            let written = output_pcm
                .write(buf)
                .with_context(|| format!("failed to write {} bytes to output PCM", buf.len()))?;
            output_buffer.advance(written);
        }
    }
}
