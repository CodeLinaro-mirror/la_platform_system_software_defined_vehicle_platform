// Copyright 2024 Google LLC

//! A simple audio mixer that pulls audio from multiple PCM devices using tinyalsa over FFI,
//! combines them and writes the result out to another PCM device.

use anyhow::{bail, Context, Result};
use clap::Parser;
use log::{debug, error, info, warn};
use std::collections::HashMap;
use std::os::fd::BorrowedFd;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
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

#[derive(serde::Deserialize, serde::Serialize, Clone, Copy, Debug)]
#[serde(transparent)]
struct ChannelMap {
    /// A 6x6 matrix used to represent which input channels contribute to which output channels,
    /// and how much.
    ///
    /// TL;DR: [to_channel][from_channel] = 0..=255; 0 = silence, 255 = max volume
    ///
    /// Each row can be used to determine how to combine the input frame to recreate one of the
    /// output frame's channels. 0 means the channel is ignored, 255 means it will be copied.
    /// Intermediate values make the input channel's sound quieter.
    ///
    /// For example, [128, 128, 0, 0, 0, 0] means: create an output channel out of first input
    /// channel at ~50% volume and the second input channel at ~50% volume.
    map: [[u8; 6]; 6],
}

impl ChannelMap {
    const fn identity() -> Self {
        Self {
            map: [
                [255, 0, 0, 0, 0, 0],
                [0, 255, 0, 0, 0, 0],
                [0, 0, 255, 0, 0, 0],
                [0, 0, 0, 255, 0, 0],
                [0, 0, 0, 0, 255, 0],
                [0, 0, 0, 0, 0, 255],
            ],
        }
    }

    const fn mono_to_stereo() -> Self {
        Self {
            map: [
                // Duplicate the mono channel to 0/1
                [255, 0, 0, 0, 0, 0],
                [255, 0, 0, 0, 0, 0],
                [0, 0, 0, 0, 0, 0],
                [0, 0, 0, 0, 0, 0],
                [0, 0, 0, 0, 0, 0],
                [0, 0, 0, 0, 0, 0],
            ],
        }
    }

    const fn surround_to_stereo() -> Self {
        Self {
            map: [
                // Even channels -> stereo channel 0
                // Odd channels -> stereo channel 1
                [255, 0, 255, 0, 255, 0],
                [0, 255, 0, 255, 0, 255],
                [0, 0, 0, 0, 0, 0],
                [0, 0, 0, 0, 0, 0],
                [0, 0, 0, 0, 0, 0],
                [0, 0, 0, 0, 0, 0],
            ],
        }
    }

    fn map<const N: usize>(&self, values: [i16; N], dest_channel: usize) -> i16 {
        values
            .into_iter()
            .enumerate()
            // Calculate on 32-bit values to avoid losing precision.
            .map(|(idx, val)| i32::from(val) * i32::from(self.map[dest_channel][idx]) / 255i32)
            .sum::<i32>()
            .clamp(i16::MIN.into(), i16::MAX.into())
            .try_into()
            .unwrap() // should never panic, value was clamped into i16 range
    }
}

/// A single audio frame, containing a fixed number of samples.
///
/// Only [i16] samples are supported.
trait Frame: Sized + Clone + Copy + PartialEq + Eq {
    fn zero() -> Self;
    fn to_mono(self, channel_map: &ChannelMap) -> MonoFrame;
    fn to_stereo(self, channel_map: &ChannelMap) -> StereoFrame;
    fn to_surround(self, channel_map: &ChannelMap) -> SurroundFrame;
    fn mix_with(self, other: impl Frame, channel_map: &ChannelMap) -> Self;
}

impl MonoFrame {
    fn from_mapped<const N: usize>(samples: [i16; N], channel_map: &ChannelMap) -> Self {
        Self { samples: [channel_map.map(samples, 0)] }
    }

    fn apply_volume(mut self, volume_percent: [i32; 1]) -> Self {
        for (sample, volume) in self.samples.iter_mut().zip(volume_percent.iter()) {
            *sample = (i32::from(*sample) * volume / 100)
                .clamp(i16::MIN.into(), i16::MAX.into())
                .try_into()
                .unwrap();
        }
        self
    }
}

impl StereoFrame {
    fn from_mapped<const N: usize>(samples: [i16; N], channel_map: &ChannelMap) -> Self {
        Self { samples: [channel_map.map(samples, 0), channel_map.map(samples, 1)] }
    }

    fn apply_volume(mut self, volume_percent: [i32; 2]) -> Self {
        for (sample, volume) in self.samples.iter_mut().zip(volume_percent.iter()) {
            *sample = (i32::from(*sample) * volume / 100)
                .clamp(i16::MIN.into(), i16::MAX.into())
                .try_into()
                .unwrap();
        }
        self
    }
}

impl SurroundFrame {
    fn from_mapped<const N: usize>(samples: [i16; N], channel_map: &ChannelMap) -> Self {
        Self {
            samples: [
                channel_map.map(samples, 0),
                channel_map.map(samples, 1),
                channel_map.map(samples, 2),
                channel_map.map(samples, 3),
                channel_map.map(samples, 4),
                channel_map.map(samples, 5),
            ],
        }
    }

    fn apply_volume(mut self, volume_percent: [i32; 6]) -> Self {
        for (sample, volume) in self.samples.iter_mut().zip(volume_percent.iter()) {
            *sample = (i32::from(*sample) * volume / 100)
                .clamp(i16::MIN.into(), i16::MAX.into())
                .try_into()
                .unwrap();
        }
        self
    }
}

impl Frame for MonoFrame {
    fn zero() -> Self {
        Self { samples: [0i16; 1] }
    }

    fn to_mono(self, channel_map: &ChannelMap) -> MonoFrame {
        MonoFrame::from_mapped(self.samples, channel_map)
    }

    fn to_stereo(self, channel_map: &ChannelMap) -> StereoFrame {
        StereoFrame::from_mapped(self.samples, channel_map)
    }

    fn to_surround(self, channel_map: &ChannelMap) -> SurroundFrame {
        SurroundFrame::from_mapped(self.samples, channel_map)
    }

    fn mix_with(self, other: impl Frame, channel_map: &ChannelMap) -> Self {
        let other = other.to_mono(channel_map);
        Self { samples: [self.samples[0].saturating_add(other.samples[0])] }
    }
}

impl Frame for StereoFrame {
    fn zero() -> Self {
        Self { samples: [0i16; 2] }
    }

    fn to_mono(self, channel_map: &ChannelMap) -> MonoFrame {
        MonoFrame::from_mapped(self.samples, channel_map)
    }

    fn to_stereo(self, channel_map: &ChannelMap) -> StereoFrame {
        StereoFrame::from_mapped(self.samples, channel_map)
    }

    fn to_surround(self, channel_map: &ChannelMap) -> SurroundFrame {
        SurroundFrame::from_mapped(self.samples, channel_map)
    }

    fn mix_with(self, other: impl Frame, channel_map: &ChannelMap) -> Self {
        let other = other.to_stereo(channel_map);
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

    fn to_mono(self, channel_map: &ChannelMap) -> MonoFrame {
        MonoFrame::from_mapped(self.samples, channel_map)
    }

    fn to_stereo(self, channel_map: &ChannelMap) -> StereoFrame {
        StereoFrame::from_mapped(self.samples, channel_map)
    }

    fn to_surround(self, channel_map: &ChannelMap) -> SurroundFrame {
        SurroundFrame::from_mapped(self.samples, channel_map)
    }

    fn mix_with(self, other: impl Frame, channel_map: &ChannelMap) -> Self {
        let other = other.to_surround(channel_map);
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

#[test]
fn test_mono_map_identity() {
    let channel_map = ChannelMap::identity();
    let frame = MonoFrame { samples: [1] };

    assert_eq!(frame.to_mono(&channel_map), frame);
    assert_eq!(frame.to_stereo(&channel_map), StereoFrame { samples: [1, 0] });
    assert_eq!(frame.to_surround(&channel_map), SurroundFrame { samples: [1, 0, 0, 0, 0, 0] });
}

#[test]
fn test_stereo_map_identity() {
    let channel_map = ChannelMap::identity();
    let frame = StereoFrame { samples: [1, 2] };

    assert_eq!(frame.to_mono(&channel_map), MonoFrame { samples: [1] });
    assert_eq!(frame.to_stereo(&channel_map), frame);
    assert_eq!(frame.to_surround(&channel_map), SurroundFrame { samples: [1, 2, 0, 0, 0, 0] });
}

#[test]
fn test_surround_map_identity() {
    let channel_map = ChannelMap::identity();
    let frame = SurroundFrame { samples: [1, 2, 3, 4, 5, 6] };

    assert_eq!(frame.to_mono(&channel_map), MonoFrame { samples: [1] });
    assert_eq!(frame.to_stereo(&channel_map), StereoFrame { samples: [1, 2] });
    assert_eq!(frame.to_surround(&channel_map), SurroundFrame { samples: [1, 2, 3, 4, 5, 6] });
}

#[test]
fn test_mono_map_to_stereo() {
    let channel_map = ChannelMap::mono_to_stereo();
    let frame = MonoFrame { samples: [1] };

    assert_eq!(frame.to_stereo(&channel_map), StereoFrame { samples: [1, 1] });
}

#[test]
fn test_surround_map_to_stereo() {
    let channel_map = ChannelMap::surround_to_stereo();
    let frame = SurroundFrame { samples: [1, 2, 3, 4, 5, 6] };

    assert_eq!(frame.to_stereo(&channel_map), StereoFrame { samples: [1 + 3 + 5, 2 + 4 + 6] });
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
    /// Input name, in the same format as is recognized by tinyalsa (for example, "hw:0,0").
    fn name(&self) -> &str;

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

    /// Channel mapping that should be applied to data read from [MixerInput::buffer()] when
    /// mixing.
    fn channel_map(&self) -> &ChannelMap;

    /// ID used to represent the input in the volume control API.
    fn volume_control_id(&self) -> &str;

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
    channel_map: ChannelMap,
    volume_control_id: String,
}

// Extract (card_id, device_id) out of a device name in the form of "hw:CARD,DEVICE".
fn get_ids_from_device_name(device_name: &str) -> Option<(u32, u32)> {
    let mut iterator = device_name.strip_prefix("hw:").map(|s| s.split(','))?;
    let card = iterator.next().and_then(|s| s.parse::<u32>().ok())?;
    let device = iterator.next().and_then(|s| s.parse::<u32>().ok())?;
    if iterator.next().is_some() {
        None
    } else {
        Some((card, device))
    }
}

// For a give device name (like "hw:1,0"), return one that should be used when exposing volume
// controls.
//
// The volume control ID is a string that represents tinyalsa device, like "hw:1,0", just as the
// device name. However, it is be different than the device name for snd-aloop devices, where
// the capture end and the matching playback end differ. For example, playing audio to hw:1,0 is
// received by the sdv_audio_mixer process on hw:1,1 (and vice versa).
//
// See https://www.alsa-project.org/wiki/Matrix:Module-aloop
fn volume_control_id_for_device(device_name: &str) -> String {
    let Some((card, device)) = get_ids_from_device_name(device_name) else {
        debug!("not a recognized device name: {device_name}; expected: hw:CARD_ID,DEVICE_ID");
        return device_name.to_owned();
    };

    let device_filename = PathBuf::from(format!("/sys/class/sound/pcmC{card}D{device}p"));
    let path = match device_filename.canonicalize() {
        Ok(path) => path.display().to_string(),
        Err(e) => {
            warn!(
                concat!(
                    "Failed to check if {} is backed by snd-aloop; assuming ",
                    "no. If this is wrong, it will result in unexpected ",
                    "behavior of audio volume controls. Reason: {:?}"
                ),
                device_name, e
            );
            return device_name.to_owned();
        }
    };
    let is_loopback = path.starts_with("/sys/devices/platform/snd_aloop");

    if is_loopback {
        format!("hw:{},{}", card, if device == 0 { 1 } else { 0 })
    } else {
        device_name.to_owned()
    }
}

impl AlsaInput {
    /// Create a new [AlsaInput] associated with a PCM described by [config], with internal buffer
    /// large enough to hold at least [buffer_duration] worth of audio data.
    fn new(dev: PcmDevice, buffer_duration: Duration) -> Result<Self> {
        let config = dev.to_pcm_config();
        let ring_buffer_size = config.buffer_size_for_duration(buffer_duration);
        let buffer = RingBuffer::with_capacity(ring_buffer_size);
        debug!("PCM {}: rate {}, channels {}", &dev.name, config.rate(), config.channels());
        let pcm = Pcm::open_by_name(&dev.name, PcmFlags::In, config)?;
        let channel_map = if let Some(channel_map) = dev.channel_map {
            channel_map
        } else {
            match config.channels() {
                1 => ChannelMap::mono_to_stereo(),
                2 => ChannelMap::identity(),
                6 => ChannelMap::surround_to_stereo(),
                channels => todo!("unsupported channel count: {}", channels),
            }
        };
        let volume_control_id = volume_control_id_for_device(&dev.name);
        debug!("volume control ID = {} for {}", &volume_control_id, &dev.name);
        Ok(AlsaInput { pcm, config, buffer, channel_map, volume_control_id })
    }
}

impl MixerInput for AlsaInput {
    fn name(&self) -> &str {
        self.pcm.name()
    }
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
    fn channel_map(&self) -> &ChannelMap {
        &self.channel_map
    }
    fn volume_control_id(&self) -> &str {
        &self.volume_control_id
    }
}

struct VolumeControls {
    controls: HashMap<String, Mutex<Vec<i32>>>,
}

const MAX_VOLUME: i32 = 100i32;

impl VolumeControls {
    fn new_from_inputs(inputs: &[impl MixerInput]) -> Self {
        let controls: HashMap<String, Mutex<Vec<i32>>> = inputs
            .iter()
            .map(|i| {
                let name = i.name().to_owned();
                let channels =
                    i.config().channels().try_into().expect("sizeof(u32) > sizeof(usize)");
                let volume = vec![MAX_VOLUME; channels];
                (name, Mutex::new(volume))
            })
            .collect();

        Self { controls }
    }

    fn get_for_device(&self, device_name: &str) -> Vec<i32> {
        let Some(volume) = self.controls.get(device_name) else {
            debug!("requested volume for invalid device: {device_name}");
            return Vec::new();
        };
        volume.lock().unwrap().clone()
    }
}

struct Mixer<I: MixerInput> {
    inputs: Vec<I>,
    // only stereo is supported as the output
    tmp_buffer: Vec<StereoFrame>,
    volume_controls: Arc<VolumeControls>,
}

impl<I: MixerInput> Mixer<I> {
    /// Create a new Mixer that pulls audio from [inputs].
    pub fn new(inputs: Vec<I>) -> Result<Self> {
        let max_frames =
            inputs.iter().map(<I as MixerInput>::buffer_capacity_in_frames).max().unwrap_or(0);
        let tmp_buffer = vec![StereoFrame::zero(); max_frames];
        let volume_controls = Arc::new(VolumeControls::new_from_inputs(&inputs));

        Ok(Self { inputs, tmp_buffer, volume_controls })
    }

    #[allow(dead_code)]
    pub fn volume_controls(&self) -> Arc<VolumeControls> {
        self.volume_controls.clone()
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
            let channel_map = *input.channel_map();
            let volume = self.volume_controls.get_for_device(input.volume_control_id());

            let to_read = max_available_frames * input.config().frame_size_bytes();
            let avail = input.buffer_mut().read_at_most(to_read);

            match channels {
                1 => {
                    let volume = <[i32; 1]>::try_from(volume).unwrap_or([MAX_VOLUME; 1]);
                    let frames = avail.as_frames::<MonoFrame>();
                    for (output, &input) in scratch.iter_mut().zip(frames) {
                        *output = output.mix_with(input.apply_volume(volume), &channel_map);
                    }
                }
                2 => {
                    let volume = <[i32; 2]>::try_from(volume).unwrap_or([MAX_VOLUME; 2]);
                    let frames = avail.as_frames::<StereoFrame>();
                    for (output, &input) in scratch.iter_mut().zip(frames) {
                        *output = output.mix_with(input.apply_volume(volume), &channel_map);
                    }
                }
                6 => {
                    let volume = <[i32; 6]>::try_from(volume).unwrap_or([MAX_VOLUME; 6]);
                    let frames = avail.as_frames::<SurroundFrame>();
                    for (output, &input) in scratch.iter_mut().zip(frames) {
                        *output = output.mix_with(input.apply_volume(volume), &channel_map);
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
    use super::{AsBytes, ChannelMap, Frame, MixerInput, Pcm, PcmConfig, RingBuffer};
    use std::os::fd::BorrowedFd;
    use std::time::Duration;

    pub(crate) struct TestInput {
        pub(crate) config: PcmConfig,
        pub(crate) buffer: RingBuffer,
        pub(crate) channel_map: ChannelMap,
    }

    impl TestInput {
        pub(crate) fn new(
            config: PcmConfig,
            channel_map: ChannelMap,
            contents: &[impl Frame],
        ) -> Self {
            let test_duration = Duration::from_millis(20);
            let buffer_size = config.buffer_size_for_duration(test_duration);
            let mut buffer = RingBuffer::with_capacity(buffer_size);
            let contents_bytes = contents.as_bytes();
            assert_eq!(buffer.write(contents_bytes), contents_bytes.len());
            Self { config, buffer, channel_map }
        }
    }

    impl MixerInput for TestInput {
        fn name(&self) -> &str {
            "hw:0,0"
        }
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
        fn channel_map(&self) -> &ChannelMap {
            &self.channel_map
        }
        fn volume_control_id(&self) -> &str {
            "hw:0,0"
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
            ChannelMap::mono_to_stereo(),
            &[MonoFrame { samples: [1] }, MonoFrame { samples: [2] }, MonoFrame { samples: [3] }],
        ),
        TestInput::new(
            config,
            ChannelMap::mono_to_stereo(),
            &[
                MonoFrame { samples: [10] },
                MonoFrame { samples: [20] },
                MonoFrame { samples: [30] },
            ],
        ),
        TestInput::new(
            config,
            ChannelMap::mono_to_stereo(),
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
            ChannelMap::identity(),
            &[
                StereoFrame { samples: [1, 4] },
                StereoFrame { samples: [2, 5] },
                StereoFrame { samples: [3, 6] },
            ],
        ),
        TestInput::new(
            config,
            ChannelMap::identity(),
            &[
                StereoFrame { samples: [10, 40] },
                StereoFrame { samples: [20, 50] },
                StereoFrame { samples: [30, 60] },
            ],
        ),
        TestInput::new(
            config,
            ChannelMap::identity(),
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
            ChannelMap::surround_to_stereo(),
            &[
                SurroundFrame { samples: [1, -1, 4, -4, 7, -7] },
                SurroundFrame { samples: [2, -2, 5, -5, 8, -8] },
                SurroundFrame { samples: [3, -3, 6, -6, 9, -9] },
            ],
        ),
        TestInput::new(
            config,
            ChannelMap::surround_to_stereo(),
            &[
                SurroundFrame { samples: [10, -10, 40, -40, 70, -70] },
                SurroundFrame { samples: [20, -20, 50, -50, 80, -80] },
                SurroundFrame { samples: [30, -30, 60, -60, 90, -90] },
            ],
        ),
        TestInput::new(
            config,
            ChannelMap::surround_to_stereo(),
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
            ChannelMap::mono_to_stereo(),
            &[MonoFrame { samples: [1] }, MonoFrame { samples: [2] }, MonoFrame { samples: [3] }],
        ),
        TestInput::new(
            PcmConfig::default().with_channels(2),
            ChannelMap::identity(),
            &[
                StereoFrame { samples: [10, 40] },
                StereoFrame { samples: [20, 50] },
                StereoFrame { samples: [30, 60] },
            ],
        ),
        TestInput::new(
            PcmConfig::default().with_channels(6),
            ChannelMap::surround_to_stereo(),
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
            ChannelMap::mono_to_stereo(),
            &[
                MonoFrame { samples: [0] },
                MonoFrame { samples: [i16::MIN] },
                MonoFrame { samples: [i16::MAX] },
            ],
        ),
        TestInput::new(
            config,
            ChannelMap::mono_to_stereo(),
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
    /// PCM device name, as recognized by tinyalsa. For example: hw:1,0.
    name: String,
    /// PCM sample rate (samples per second), for example 44100.
    rate: Option<u32>,
    /// Number of channels in a PCM frame.
    channel_count: Option<u32>,
    /// A matrix used to shuffle data around channels.
    channel_map: Option<ChannelMap>,
    /// Maximum number of clients that can play audio through this device at the same time.
    ///
    /// The mixer will attempt to create that many PCM capture streams, so setting this higher than
    /// the number supported by the ALSA loopback device will fail.
    max_clients: Option<u32>,
}

impl Default for PcmDevice {
    fn default() -> Self {
        Self {
            name: "hw:0,0".to_owned(),
            rate: None,
            channel_count: None,
            channel_map: None,
            max_clients: None,
        }
    }
}

impl PcmDevice {
    fn to_pcm_config(&self) -> tinyalsa::PcmConfig {
        let mut config = tinyalsa::PcmConfig::default();
        if let Some(rate) = self.rate {
            config = config.with_rate(FrameCount::from(rate));
        }
        if let Some(channels) = self.channel_count {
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
            bail!("audio mixer config file not found: {}", config_path.display());
        }
        Err(other_error) => return Err(other_error.into()),
    };

    if args.print_config {
        eprintln!("Using config:");
        eprintln!("{}", serde_json::to_string_pretty(&config)?);
    }

    Ok(config)
}

fn try_main() -> Result<()> {
    let Config { inputs, output } = get_config()?;
    let buffer_duration = Duration::from_millis(40);

    let inputs = inputs
        .iter()
        .flat_map(|dev| {
            (0..dev.max_clients.unwrap_or(1)).map(|_| AlsaInput::new(dev.clone(), buffer_duration))
        })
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

fn main() -> Result<()> {
    sdv_log::init_logger("sdv_audio_mixer")?;
    try_main().inspect_err(|e| error!("{e:#?}"))
}
