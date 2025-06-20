// Copyright 2024 Google LLC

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
