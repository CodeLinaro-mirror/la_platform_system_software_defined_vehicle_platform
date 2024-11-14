// Copyright 2024 Google LLC

//! A simple audio mixer that pulls audio from multiple PCM devices using tinyalsa over FFI,
//! combines them and writes the result out to another PCM device.

use anyhow::{Context, Result};
use clap::Parser;
use log::{error, info};
use std::path::PathBuf;
use std::time::Duration;

mod ring_buffer;
mod tinyalsa;

use ring_buffer::RingBuffer;
use tinyalsa::{round_down_to_multiple_of, FrameCount, Pcm, PcmConfig, PcmFlags};

#[derive(Clone, Copy)]
#[repr(transparent)]
struct Frame {
    samples: [i16; 2],
}

impl Frame {
    fn zero() -> Self {
        Self { samples: [0i16; 2] }
    }

    fn mix_with(&self, other: Frame) -> Self {
        Self {
            samples: [
                self.samples[0].saturating_add(other.samples[0]),
                self.samples[1].saturating_add(other.samples[1]),
            ],
        }
    }
}

trait AsBytes {
    fn as_bytes(&self) -> &[u8];
    fn as_bytes_mut(&mut self) -> &mut [u8];
}

trait AsFrames {
    fn as_frames(&self) -> &[Frame];
}

impl AsFrames for [u8] {
    fn as_frames(&self) -> &[Frame] {
        let ptr = self.as_ptr() as *const Frame;
        let size = std::mem::size_of_val(self);
        let element_size = std::mem::size_of::<Frame>();

        assert!(ptr.is_aligned());
        assert!(size % element_size == 0);

        // SAFETY:
        // * ptr is correctly aligned.
        // * slice size is a multiple of element_size.
        // * Frame layout is the same as [i16; 2] due to repr(transparent)
        unsafe { std::slice::from_raw_parts(ptr, size / element_size) }
    }
}

impl AsBytes for [Frame] {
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

struct MixerInput {
    pcm: Pcm,
    buffer: RingBuffer,
}

struct Mixer {
    inputs: Vec<MixerInput>,
    tmp_buffer: Vec<Frame>,
}

impl Mixer {
    /// Create a new Mixer that pulls audio from [inputs]. The PCMs are initialized using their
    /// respective configs, and the intermediate buffer for storing mixed audio will be large
    /// enough to hold [buffer_duration] worth of audio.
    pub fn new(inputs: &[PcmDevice], buffer_duration: Duration) -> Result<Self> {
        let inputs = inputs
            .iter()
            .map(|dev| -> Result<MixerInput> {
                let config: PcmConfig = dev.to_pcm_config();
                let ring_buffer_size = config.buffer_size_for_duration(buffer_duration);
                let buffer = RingBuffer::with_capacity(ring_buffer_size);
                let pcm = Pcm::open_by_name(&dev.name, PcmFlags::In, config)?;
                Ok(MixerInput { pcm, buffer })
            })
            .collect::<std::result::Result<Vec<_>, _>>()
            .context("failed to open input PCMs")?;

        let max_buffer_size = inputs.iter().map(|input| input.buffer.capacity()).max().unwrap_or(0);
        let tmp_buffer = vec![Frame::zero(); max_buffer_size / std::mem::size_of::<Frame>()];

        Ok(Self { inputs, tmp_buffer })
    }

    /// Wait until more data becomes available on any input and read it.
    pub fn poll_inputs(&mut self) -> Result<()> {
        use rustix::event::{poll, PollFd, PollFlags};

        let fds: Vec<_> = self.inputs.iter().map(|input| input.pcm.fd()).collect();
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
                .pcm
                .read(self.tmp_buffer.as_mut_slice().as_bytes_mut())
                .context("failed to read input PCM buffer")?;
            input.buffer.write(read);
        }

        Ok(())
    }

    /// Mix all the inputs and return a buffer that contains the result.
    pub fn mix(&mut self) -> Result<&[u8]> {
        let available = self.inputs.iter().map(|input| input.buffer.len()).max().unwrap();
        let available_frames = available / std::mem::size_of::<Frame>();

        let scratch = &mut self.tmp_buffer[..available_frames];
        scratch.fill(Frame::zero());
        for input in &mut self.inputs {
            let avail = input.buffer.read();
            let avail = avail.as_frames();
            for (output, input) in scratch.iter_mut().zip(avail) {
                *output = output.mix_with(*input);
            }
        }

        Ok(scratch.as_bytes())
    }
}

#[derive(serde::Deserialize, Clone)]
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

#[derive(serde::Deserialize)]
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
    match std::fs::read_to_string(&config_path) {
        Ok(config) => Ok(serde_json::from_str(&config)?),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            error!("audio mixer config file not found: {}, using defaults", config_path.display());
            Ok(Config::default())
        }
        Err(other_error) => Err(other_error.into()),
    }
}

fn main() -> Result<()> {
    let Config { inputs, output } = get_config()?;
    let buffer_duration = Duration::from_millis(40);

    let mut mixer = Mixer::new(&inputs, buffer_duration).context("failed to create mixer")?;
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
