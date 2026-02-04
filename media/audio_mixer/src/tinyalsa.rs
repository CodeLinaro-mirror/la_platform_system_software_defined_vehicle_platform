// Copyright (C) 2026 The Android Open Source Project
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//     http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.

use std::ffi::CString;
use std::os::fd::BorrowedFd;
use std::ptr::NonNull;
use std::time::Duration;

/// Round [value] down to the nearest [multiple_of].
pub fn round_down_to_multiple_of(value: usize, multiple_of: usize) -> usize {
    value / multiple_of * multiple_of
}

/// Round [value] up to the nearest [multiple_of].
pub fn round_up_to_multiple_of(value: usize, multiple_of: usize) -> usize {
    round_down_to_multiple_of(value + multiple_of - 1, multiple_of)
}

/// Rust wrapper over FFI pcm_config struct.
#[derive(Clone, Copy)]
pub struct PcmConfig(tinyalsa_bindgen::pcm_config);

impl Default for PcmConfig {
    fn default() -> Self {
        Self(tinyalsa_bindgen::pcm_config {
            channels: 2,
            rate: 48000,
            period_size: 1024,
            period_count: 16,
            format: tinyalsa_bindgen::pcm_format_PCM_FORMAT_S16_LE,
            start_threshold: 0,
            stop_threshold: 0,
            silence_threshold: 0,
            silence_size: 0,
            avail_min: 0,
        })
    }
}

impl PcmConfig {
    // A subset of accessors that's actually in use.

    /// Return a copy of the config with [channels] updated.
    pub fn with_channels(self, channels: u32) -> Self {
        Self(tinyalsa_bindgen::pcm_config { channels, ..self.0 })
    }

    /// Return a copy of the config with [rate] updated.
    pub fn with_rate(self, rate: FrameCount) -> Self {
        Self(tinyalsa_bindgen::pcm_config { rate: rate.0, ..self.0 })
    }

    /// Number of channels configured.
    pub fn channels(&self) -> u32 {
        self.0.channels
    }

    /// Playback rate, in frames per second.
    pub fn rate(&self) -> FrameCount {
        FrameCount(self.0.rate)
    }

    /// Period/fragment size, the amount of frames handled by the driver at a time.
    pub fn period_size(&self) -> FrameCount {
        FrameCount(self.0.period_size)
    }

    fn format(&self) -> tinyalsa_bindgen::pcm_format {
        self.0.format
    }

    /// How big (in bytes) is a single PCM frame with this config?
    pub fn frame_size_bytes(&self) -> usize {
        // Other formats are not supported.
        assert!(self.format() == tinyalsa_bindgen::pcm_format_PCM_FORMAT_S16_LE);
        let channels =
            usize::try_from(self.channels()).expect("sizeof(usize) < sizeof(u32) unsupported");
        let sample_size = std::mem::size_of::<i16>();
        sample_size * channels
    }

    /// How big (in bytes) should a buffer be to hold at least [duration] of audio with those parameters.
    pub fn buffer_size_for_duration(&self, duration: Duration) -> usize {
        // Other formats are not supported.
        assert!(self.format() == tinyalsa_bindgen::pcm_format_PCM_FORMAT_S16_LE);

        // Rust technically supports platforms where sizeof(usize) == 2, so u32 -> usize conversion
        // can fail. It will never fail on any reasonable 32-bit/64-bit platforms.

        let rate = usize::try_from(self.rate().0).expect("sizeof(usize) < sizeof(u32) unsupported");
        let period_size_frames =
            usize::try_from(self.period_size().0).expect("sizeof(usize) < sizeof(u32) unsupported");

        // usize::MAX microseconds is over 70 minutes on 32-bit platforms and over 500_000 years on
        // 64-bit platforms. We would run out of RAM trying to create a buffer that big.
        let duration_micros = usize::try_from(duration.as_micros())
            .expect("duration over usize::MAX microseconds unsupported");
        let second_micros = usize::try_from(Duration::from_secs(1).as_micros())
            .expect("usize::MAX < 1_000_000 unsupported");
        let frames_for_duration = rate * duration_micros / second_micros;

        let total_frames = round_up_to_multiple_of(frames_for_duration, period_size_frames);
        total_frames * self.frame_size_bytes()
    }
}

#[test]
fn test_pcm_config_builder_api() {
    let test_channels: u32 = 100;
    let test_rate: FrameCount = FrameCount::from(200000u32);

    let config = PcmConfig::default().with_channels(test_channels).with_rate(test_rate);

    assert_eq!(config.channels(), test_channels);
    assert_eq!(config.rate(), test_rate);
}

bitflags::bitflags! {
    /// Flags used to create a [Pcm]. There's more, but we only use In/Out.
    pub struct PcmFlags : u32 {
        const Out = tinyalsa_bindgen::PCM_OUT;
        const In = tinyalsa_bindgen::PCM_IN;
    }
}

/// Rust wrapper over tinyaplsa pcm object.
pub struct Pcm {
    ptr: NonNull<tinyalsa_bindgen::pcm>,
    name: String,
}

#[derive(PartialEq, Eq, PartialOrd, Ord, Clone, Copy, Debug)]
pub struct FrameCount(u32);

impl From<u32> for FrameCount {
    fn from(val: u32) -> Self {
        Self(val)
    }
}

impl TryFrom<usize> for FrameCount {
    type Error = std::num::TryFromIntError;

    fn try_from(val: usize) -> Result<Self, Self::Error> {
        Ok(Self(val.try_into()?))
    }
}

impl std::fmt::Display for FrameCount {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

#[test]
fn test_framecount_fmt() {
    let value = FrameCount::from(123u32);

    let value_str = value.to_string();

    assert_eq!(value_str, "123");
}

fn tinyalsa_result_to_rust(result: i32) -> Result<usize, std::io::Error> {
    if result < 0 {
        Err(std::io::Error::from_raw_os_error(-result))
    } else {
        let result = usize::try_from(result).expect("sizeof(usize) < sizeof(i32) unsupported");
        Ok(result)
    }
}

impl Pcm {
    // Create PCM device out of given file. [name] should be of the form "hw:C,D", where C is the
    // card number and D - device number. For example, hw:1,2 corresponds to a /dev/snd/pcmC1D2p or
    // /dev/snd/pcmC1D2c (depending on the flags).
    pub fn open_by_name(
        name: &str,
        flags: PcmFlags,
        mut config: PcmConfig,
    ) -> std::result::Result<Self, std::io::Error> {
        let cstr = CString::new(name)?;
        // SAFETY:
        // * [name] is a valid null-terminated string.
        // * [flags]: is validated by construction of [PcmFlags].
        // * [config] is a pointer to a correctly initialized pcm_config object.
        let pcm = unsafe {
            tinyalsa_bindgen::pcm_open_by_name(cstr.as_ptr(), flags.bits(), &mut config.0 as *mut _)
        };
        let Some(pcm) = NonNull::new(pcm) else {
            let err = std::io::Error::last_os_error();
            return Err(err);
        };

        let pcm = Self { ptr: pcm, name: name.to_owned() };
        if !pcm.is_ready() {
            return Err(std::io::ErrorKind::PermissionDenied.into());
        }

        Ok(pcm)
    }

    fn is_ready(&self) -> bool {
        // SAFETY: pcm was initialized by a successful [open_by_name] call.
        unsafe { tinyalsa_bindgen::pcm_is_ready(self.ptr.as_ptr()) != 0 }
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn bytes_to_frames(&self, bytes: usize) -> Result<FrameCount, std::io::Error> {
        let Ok(bytes) = u32::try_from(bytes) else {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                format!("{bytes} cannot be represented as 32-bit unsigned integer"),
            ));
        };
        // SAFETY: pcm was initialized by a successful [open_by_name] call.
        Ok(FrameCount(unsafe { tinyalsa_bindgen::pcm_bytes_to_frames(self.ptr.as_ptr(), bytes) }))
    }

    pub fn frames_to_bytes(&self, frames: FrameCount) -> Result<usize, std::io::Error> {
        // SAFETY: pcm was initialized by a successful [open_by_name] call.
        let bytes = unsafe { tinyalsa_bindgen::pcm_frames_to_bytes(self.ptr.as_ptr(), frames.0) };
        let Ok(bytes) = usize::try_from(bytes) else {
            // Unreachable on 64-bit platforms where usize::MAX > u32::MAX.
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                format!("{bytes} cannot be represented as usize"),
            ));
        };
        Ok(bytes)
    }

    /// Read bytes from PCM into [out]. Returns a filled subslice of [out].
    pub fn read<'buf>(&mut self, out: &'buf mut [u8]) -> Result<&'buf [u8], std::io::Error> {
        let frames = self.bytes_to_frames(out.len())?;
        if frames == FrameCount(0) {
            return Ok(&out[..0]);
        }
        // SAFETY:
        // * pcm was initialized by a successful [open_by_name] call.
        // * out is a valid pointer to a buffer that can hold [frames] PCM frames, as calculated by
        //   pcm_frames_to_bytes FFI call.
        let result_frames = unsafe {
            tinyalsa_bindgen::pcm_readi(self.ptr.as_ptr(), out.as_mut_ptr() as *mut _, frames.0)
        };

        let result_frames = tinyalsa_result_to_rust(result_frames)?;
        let Ok(result_frames) = FrameCount::try_from(result_frames) else {
            return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, format!("frame count returned from pcm_readi ({result_frames}) cannot be represented as 32-bit unsigned integer")));
        };

        let result_bytes = self.frames_to_bytes(result_frames)?;
        Ok(&out[..result_bytes])
    }

    /// Write [bytes] into the PCM. Returns number of bytes written. May return after a short write.
    pub fn write(&mut self, bytes: &[u8]) -> Result<usize, std::io::Error> {
        let frames = self.bytes_to_frames(bytes.len())?;
        if frames == FrameCount(0) {
            return Ok(0);
        }
        // SAFETY:
        // * pcm was initialized by a successful [open_by_name] call.
        // * out is a valid pointer to a buffer that contains [frames] PCM frames, as calculated by
        //   pcm_bytes_to_frames FFI call.
        let result = unsafe {
            tinyalsa_bindgen::pcm_writei(self.ptr.as_ptr(), bytes.as_ptr() as *const _, frames.0)
        };
        let frames = tinyalsa_result_to_rust(result)?;
        let Ok(frames) = FrameCount::try_from(frames) else {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                format!("frame count of {frames} cannot be represented as 32-bit unsigned integer"),
            ));
        };

        self.frames_to_bytes(frames)
    }

    /// Return a file descriptor associated with this PCM device. Can be used with poll().
    pub fn fd(&self) -> BorrowedFd<'_> {
        // SAFETY: pcm was initialized by a successful [open_by_name] call.
        unsafe { BorrowedFd::borrow_raw(tinyalsa_bindgen::pcm_get_poll_fd(self.ptr.as_ptr())) }
    }
}

impl Drop for Pcm {
    fn drop(&mut self) {
        // SAFETY: pcm was initialized by a successful [open_by_name] call.
        unsafe {
            tinyalsa_bindgen::pcm_close(self.ptr.as_ptr());
        }
    }
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use std::os::fd::AsRawFd;
    use std::time::{Duration, Instant};

    // First audio mixer input.
    const TEST_OUTPUT: &str = "hw:1,0";

    // virtio-snd microphone.
    const TEST_INPUT: &str = "hw:0,0";

    pub fn retry_on_error<T, E>(timeout: Duration, f: impl Fn() -> Result<T, E>) -> Result<T, E> {
        let start = Instant::now();

        loop {
            let result = f();
            if result.is_ok() {
                return result;
            }
            if Instant::now() - start > timeout {
                return result;
            }
        }
    }

    #[test]
    fn test_pcm_open_fails_on_name_with_nullbytes() {
        let config = PcmConfig::default();

        let pcm = Pcm::open_by_name("hw:0,0\0", PcmFlags::Out, config);

        assert!(pcm.is_err());
    }

    #[test]
    fn test_pcm_open_fails_on_invalid_name() {
        let config = PcmConfig::default();

        let pcm = Pcm::open_by_name("not a PCM device", PcmFlags::Out, config);

        assert!(pcm.is_err());
    }

    #[test]
    fn test_pcm_open() {
        let config = PcmConfig::default();

        let pcm = Pcm::open_by_name(TEST_OUTPUT, PcmFlags::Out, config).expect("pcm open failed");

        assert_ne!(pcm.fd().as_raw_fd(), -1);
        assert_eq!(pcm.name(), "hw:1,0");
    }

    #[cfg(target_pointer_width = "64")]
    #[test]
    fn test_pcm_bytes_to_frames_out_of_range() {
        let config = PcmConfig::default();
        let pcm = Pcm::open_by_name(TEST_OUTPUT, PcmFlags::Out, config).expect("pcm open failed");

        // This fails to compile on architectures where sizeof(usize) <= sizeof(u32)
        const OVER_U32_MAX: usize = 1usize << 32;
        assert!(pcm.bytes_to_frames(OVER_U32_MAX).is_err());
    }

    #[test]
    fn test_pcm_write() {
        let config = PcmConfig::default();
        let mut pcm = Pcm::open_by_name(TEST_OUTPUT, PcmFlags::Out, config).unwrap();
        let data = [0u8; 1024];

        let written = pcm.write(&data).expect("pcm write failed");

        assert_eq!(written, data.len());
    }

    #[test]
    fn test_pcm_write_empty() {
        let config = PcmConfig::default();
        let mut pcm = Pcm::open_by_name(TEST_OUTPUT, PcmFlags::Out, config).unwrap();
        let data = [0u8; 0];

        let written = pcm.write(&data).expect("pcm write failed");

        assert_eq!(written, data.len());
    }

    #[test]
    fn test_pcm_write_error() {
        let config = PcmConfig::default();
        let mut pcm = Pcm::open_by_name(TEST_OUTPUT, PcmFlags::Out, config).unwrap();
        let data = [0u8; 1024];
        // Invalidate the underlying file descriptor to force operations to fail.
        // SAFETY: FD was created by a successful [Pcm::open_by_name] call.
        unsafe { libc::close(pcm.fd().as_raw_fd()) };

        let result = pcm.write(&data);

        assert!(result.is_err());
    }

    #[test]
    fn test_pcm_read() {
        let config = PcmConfig::default();
        // TODO: b/429101895 - Accessing the microphone device concurrently is not possible, and
        // reopening it after closing fails with EPERM for an indeterminate amount of time. Reuse
        // the same [Pcm] for multiple logical test cases.
        let mut pcm = tests::retry_on_error(Duration::from_secs(3), || {
            Pcm::open_by_name(TEST_INPUT, PcmFlags::In, config)
        })
        .unwrap();

        // Regular read
        let mut data = vec![0u8; pcm.frames_to_bytes(config.period_size()).unwrap()];
        let read = pcm.read(data.as_mut_slice()).expect("pcm read failed");
        assert_eq!(read.len(), data.len());

        // 0-sized read
        let mut data = Vec::new();
        let read = pcm.read(data.as_mut_slice()).expect("pcm read failed");
        assert_eq!(read.len(), data.len());

        // Invalidate the underlying file descriptor to force operations to fail.
        // SAFETY: FD was created by a successful [Pcm::open_by_name] call.
        unsafe { libc::close(pcm.fd().as_raw_fd()) };
        let mut data = vec![0u8; pcm.frames_to_bytes(config.period_size()).unwrap()];
        let result = pcm.read(data.as_mut_slice());
        assert!(result.is_err());
    }
}
