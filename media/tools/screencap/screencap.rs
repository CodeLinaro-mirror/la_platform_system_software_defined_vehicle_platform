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

//! A command-line utility that allows capturing screenshots by grabbing them directly from DRM
//! framebuffers.
//!
//! This approach is similar to what ffmpeg's "kmsgrab" [1] does, and boils down to:
//!
//! 1. Open a DRM device /dev/dri/card*.
//! 2. Enumerate all DRM planes [2] known to the DRM device. Each connected display will have at
//!    least one plane - the primary one.
//! 3. For each found plane:
//!    3.1. Get its associated DRM framebuffer if one exists; and the framebuffer's current DRM buffer.
//!    3.2. The DRM buffer contains pixel data that we care about. We turn the buffer handle into a
//!    DMA-BUF file descriptor (AKA "PRIME fd").
//!    3.3. Wrap the DMA-BUF fd into a GBM buffer object.
//!    3.4. mmap the GBM buffer object contents into userspace memory.
//!    3.5. Signal to the kernel that we're going to access the DMA-BUF memory by issuing a
//!    DMA_BUF_IOCTL_SYNC [3].
//!    3.6. Read the buffer data from mmap'ed memory.
//!    3.7. Signal to the kernel that we're not going to access the DMA-BUF any more with another
//!    DMA_BUF_IOCTL_SYNC.
//!
//! [1] https://github.com/FFmpeg/FFmpeg/blob/master/libavdevice/kmsgrab.c
//! [2] https://www.kernel.org/doc/html/v4.15/gpu/drm-kms.html
//! [3] https://docs.kernel.org/driver-api/dma-buf.html#cpu-access-to-dma-buffer-objects
use anyhow::{bail, Context, Result};
use clap::Parser;
use drm::buffer::DrmFourcc;
use drm::control::{framebuffer, Device as _};
use drm::Device as _;
use std::ffi::c_void;
use std::mem::MaybeUninit;
use std::os::fd::{AsFd, OwnedFd};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug)]
/// drm::Device implementation required by drm/gbm crates.
struct Card(std::fs::File);

impl std::os::unix::io::AsFd for Card {
    fn as_fd(&self) -> std::os::unix::io::BorrowedFd<'_> {
        self.0.as_fd()
    }
}

impl Card {
    fn open(path: &Path) -> Result<Self> {
        let mut options = std::fs::OpenOptions::new();
        options.read(true);
        options.write(true);
        Ok(Card(options.open(path).with_context(|| format!("failed to open {}", path.display()))?))
    }
}

impl drm::Device for Card {}
impl drm::control::Device for Card {}

/// DMA_BUF_IOCTL_SYNC implementation for rustix ioctl.
///
/// The userspace has to notify the kernel that it's going to access DMA-BUF data to give it a
/// change to ensure data coherency. To do this, one needs to perform DMA_BUF_IOCTL_SYNC ioctl with
/// DMA_BUF_SYNC_START | DMA_BUF_SYNC_READ before, and DMA_BUF_SYNC_END after accessing the
/// mmap()'ed memory.
///
/// Details: https://docs.kernel.org/driver-api/dma-buf.html#cpu-access-to-dma-buffer-objects
struct IoctlDmaBufSync(dmabuf_bindgen::dma_buf_sync);

bitflags::bitflags! {
    struct DmaBufSyncFlags: u64 {
        // These are just the flags we use
        const START = dmabuf_bindgen::DMA_BUF_SYNC_START as u64;
        const END = dmabuf_bindgen::DMA_BUF_SYNC_END as u64;
        const READ = dmabuf_bindgen::DMA_BUF_SYNC_READ as u64;
    }
}

impl IoctlDmaBufSync {
    fn new(flags: DmaBufSyncFlags) -> Self {
        IoctlDmaBufSync(dmabuf_bindgen::dma_buf_sync { flags: flags.bits() })
    }
}

// SAFETY:
// * DMA_BUF_IOCTL_SYNC is defined in linux userapi headers [1] as
//  `_IOW(DMA_BUF_BASE, 0, struct dma_buf_sync)`.
// * DMA_BUF_IOCTL_SYNC takes `struct dma_buf_sync` as an input argument, and does not return data.
// * flags passed through dma_buf_sync struct are verified by DmaBufSyncFlags enum.
// * DMA_BUF_IOCTL_SYNC may mutate mmap'ed data (IS_MUTATING == true)
//
// [1] https://cs.android.com/android/platform/superproject/main/+/main:bionic/libc/kernel/uapi/linux/dma-buf.h;l=29;drc=180edefbd287c39caeb9d48784a9a10ac35f3636
unsafe impl rustix::ioctl::Ioctl for IoctlDmaBufSync {
    type Output = ();

    const IS_MUTATING: bool = true;

    fn opcode(&self) -> rustix::ioctl::Opcode {
        rustix::ioctl::opcode::write::<dmabuf_bindgen::dma_buf_sync>(
            dmabuf_bindgen::DMA_BUF_BASE,
            0,
        )
    }

    fn as_ptr(&mut self) -> *mut c_void {
        &mut self.0 as *mut _ as *mut c_void
    }

    unsafe fn output_from_ptr(
        _out: rustix::ioctl::IoctlOutput,
        _extract_output: *mut c_void,
    ) -> rustix::io::Result<Self::Output> {
        Ok(())
    }
}

/// A scoped guard that ensures mmap'ed DMA-BUF read coherency.
struct DmaBufSync {
    fd: OwnedFd,
}

impl DmaBufSync {
    fn new(dmabuf_fd: OwnedFd) -> Result<Self> {
        // SAFETY:
        // * fd is a valid DRM device file descriptor.
        // * IoctlDmaBufSync definition is verified.
        unsafe {
            rustix::ioctl::ioctl(
                dmabuf_fd.as_fd(),
                IoctlDmaBufSync::new(DmaBufSyncFlags::START | DmaBufSyncFlags::READ),
            )?
        }
        Ok(Self { fd: dmabuf_fd })
    }
}

impl Drop for DmaBufSync {
    fn drop(&mut self) {
        // SAFETY:
        // * fd was verified to be a valid DRM device file descriptor on DmaBufSync construction.
        // * IoctlDmaBufSync definition is verified.
        //
        // Return value intentionally ignored, we can't propagate it from the destructor.
        let _ = unsafe {
            rustix::ioctl::ioctl(
                self.fd.as_fd(),
                IoctlDmaBufSync::new(DmaBufSyncFlags::END | DmaBufSyncFlags::READ),
            )
        };
    }
}

/// Read image pixels for a GBM buffer object.
///
/// [gbm] must match the device that manages the GBM buffer object.
///
/// The pixel format matches the GBM buffer object. Only the first plane is captured.
fn gbm_bo_read_pixels(
    gbm: &gbm::Device<impl drm::Device + 'static>,
    gbm_bo: &gbm::BufferObject<()>,
    bytes_per_pixel: usize,
) -> Result<Vec<u8>> {
    const PLANE: i32 = 0;

    let width_u32 = gbm_bo.width()?;
    let height_u32 = gbm_bo.height()?;
    let width = usize::try_from(width_u32)?;
    let height = usize::try_from(height_u32)?;

    let stride = gbm_bo.stride_for_plane(PLANE)?;
    let stride = usize::try_from(stride)?;

    let mut pixels = Vec::with_capacity(width * height);
    let dmabuf_fd = gbm_bo.fd().context("failed to get dmabuf fd from BO")?;
    gbm_bo.map(gbm, 0, 0, width_u32, height_u32, |mapped_bo| {
        let _sync = DmaBufSync::new(dmabuf_fd);
        for row in 0..height {
            let offset = row * stride;
            pixels.extend(&mapped_bo.buffer()[offset..offset + width * bytes_per_pixel]);
        }
    })??;
    Ok(pixels)
}

// Switch pixel data from RGBA to BGRA byte order.
fn bgra_from_rgba(pixels: &[u8]) -> Vec<u8> {
    pixels.chunks(4).flat_map(|pix| [pix[2], pix[1], pix[0], pix[3]]).collect()
}

// Reverse the row order of pixel data.
//
// row_size_bytes is the size, in bytes, of a single row within the pixels buffer.
// The function assumes no padding after each row.
fn topdown_to_bottomup(pixels: &[u8], row_size_bytes: usize) -> Vec<u8> {
    pixels.chunks(row_size_bytes).rev().flatten().copied().collect()
}

// Round `value` up to the next multiple of `multiple_of`.
fn next_multiple_of(value: usize, multiple_of: usize) -> usize {
    value.div_ceil(multiple_of) * multiple_of
}

// Zero-pad every `row_size_bytes`-long chunk of `pixels` to ensure its length is a multiple of
// `multiple_of_bytes`.
fn pad_rows_to_multiple_of(
    pixels: &[u8],
    row_size_bytes: usize,
    multiple_of_bytes: usize,
) -> Vec<u8> {
    let new_row_size = next_multiple_of(row_size_bytes, multiple_of_bytes);

    pixels
        .chunks(row_size_bytes)
        .flat_map(|row| {
            let mut row = Vec::from(row);
            row.resize(new_row_size, 0);
            row
        })
        .collect()
}

const BITMAP_FILE_HEADER_SIZE: usize = 14;
const BITMAP_INFO_HEADER_SIZE: usize = 40;
const TOTAL_BITMAP_HEADER_SIZE: usize = BITMAP_FILE_HEADER_SIZE + BITMAP_INFO_HEADER_SIZE;

// Serialize pixel data as a BMP file.
//
// The pixel data has to be a multiple of [width] pixels long.
fn make_bmp(pixels: &[u8], width: usize, pixel_format: DrmFourcc) -> Result<Vec<u8>> {
    eprintln!("pixel format: {pixel_format:?}");
    // BMP reverses rows, uses (A)BGR (big-endian, AKA RGB(A) little-endian), and assumes rows are
    // padded to multiple of 4B
    let (pixels, bytes_per_pixel) = match pixel_format {
        // Note: orderings in names are little-endian
        DrmFourcc::Argb8888 | DrmFourcc::Xrgb8888 => (bgra_from_rgba(pixels), 4),
        _ => bail!(
            "pixel format {:?} not supported by the tool. Please file a go/sdv-media-bug",
            pixel_format
        ),
    };
    let width_bytes = width * bytes_per_pixel;
    let height = pixels.len() / width_bytes;
    let pixels = topdown_to_bottomup(&pixels, width_bytes);
    let pixels = pad_rows_to_multiple_of(&pixels, width_bytes, 4);

    let file_size = TOTAL_BITMAP_HEADER_SIZE + pixels.len();
    let mut file_content = Vec::new();

    // bitmap file header
    file_content.extend(b"BM");
    file_content.extend(u32::try_from(file_size)?.to_le_bytes());
    file_content.extend([0, 0, 0, 0]); // reserved bytes
                                       // pixel data offset from start of file
    file_content.extend(u32::try_from(TOTAL_BITMAP_HEADER_SIZE)?.to_le_bytes());

    // bitmap info header
    // pixel data offset from start of this header
    file_content.extend(u32::try_from(BITMAP_INFO_HEADER_SIZE)?.to_le_bytes());
    file_content.extend(u32::try_from(width)?.to_le_bytes());
    file_content.extend(u32::try_from(height)?.to_le_bytes());
    file_content.extend(1u16.to_le_bytes()); // 1 plane
    file_content.extend(u16::try_from(bytes_per_pixel * 8)?.to_le_bytes()); // bit depth
    file_content.resize(TOTAL_BITMAP_HEADER_SIZE, 0); // pad rest of the header with zeros

    // pixel data
    file_content.extend(pixels);

    Ok(file_content)
}

#[test]
fn test_make_bmp_argb_2_rows() {
    const PIXELS: [u8; 8] = [1, 2, 3, 4, 5, 6, 7, 8];
    const WIDTH: usize = 1;
    // rows reversed, rgba -> bgra
    const EXPECTED_PIXELS: [u8; 8] = [7, 6, 5, 8, 3, 2, 1, 4];

    let data = make_bmp(&PIXELS, WIDTH, DrmFourcc::Argb8888).expect("failed to serialize bmp");
    assert_eq!(data.len(), TOTAL_BITMAP_HEADER_SIZE + EXPECTED_PIXELS.len());
    assert_eq!(&data[TOTAL_BITMAP_HEADER_SIZE..], &EXPECTED_PIXELS);
}

#[test]
fn test_make_bmp_xrgb_2_rows() {
    const PIXELS: [u8; 8] = [1, 2, 3, 4, 5, 6, 7, 8];
    const WIDTH: usize = 1;
    // rows reversed, rgbx -> bgrx
    const EXPECTED_PIXELS: [u8; 8] = [7, 6, 5, 8, 3, 2, 1, 4];

    let data = make_bmp(&PIXELS, WIDTH, DrmFourcc::Xrgb8888).expect("failed to serialize bmp");
    assert_eq!(data.len(), TOTAL_BITMAP_HEADER_SIZE + EXPECTED_PIXELS.len());
    assert_eq!(&data[TOTAL_BITMAP_HEADER_SIZE..], &EXPECTED_PIXELS);
}

// Save pixel data as a BMP file, under given path.
//
// The pixel data has to be a multiple of [width] pixels long.
fn save_as_bmp(path: &Path, pixels: &[u8], width: usize, pixel_format: DrmFourcc) -> Result<()> {
    let bmp = make_bmp(pixels, width, pixel_format).context("failed to serialize BMP")?;
    std::fs::write(path, bmp).with_context(|| format!("failed to write to {}", path.display()))
}

fn transpose_slice<T, E, const N: usize>(slice: [Result<T, E>; N]) -> Result<[T; N], E> {
    let mut result = [const { MaybeUninit::uninit() }; N];
    for (idx, elem) in slice.into_iter().enumerate() {
        result[idx].write(elem?);
    }
    Ok(result.map(|e| {
        // SAFETY: initialized by loop above.
        unsafe { e.assume_init() }
    }))
}

// Save contents of the DRM framebuffer `fb_handle`, associated with the DRM `device`, to a BMP
// file at `output_path`.
fn save_framebuffer(
    device: &gbm::Device<Card>,
    output_path: &Path,
    fb_handle: framebuffer::Handle,
) -> Result<()> {
    let fb_bpp = device
        .get_framebuffer(fb_handle)
        .with_context(|| format!("failed to get framebuffer {fb_handle:?}"))?
        .bpp();
    let bytes_per_pixel = usize::try_from(fb_bpp / 8)?;

    let fb_info = device
        .get_planar_framebuffer(fb_handle)
        .with_context(|| format!("failed to get framebuffer {fb_handle:?}"))?;

    let dmabuf_fds = fb_info.buffers().map(|handle_opt| {
        handle_opt
            .map(|handle| {
                device
                    .buffer_to_prime_fd(handle, 0)
                    .with_context(|| format!("failed to get prime fd for {handle:?}"))
            })
            .transpose()
    });
    let dmabuf_fds: [Option<OwnedFd>; 4] = transpose_slice(dmabuf_fds)?;
    // I gave up trying to get rustc to accept the iterator version of this.
    let borrowed_dmabuf_fds = [
        dmabuf_fds[0].as_ref().map(|fd| fd.as_fd()),
        dmabuf_fds[1].as_ref().map(|fd| fd.as_fd()),
        dmabuf_fds[2].as_ref().map(|fd| fd.as_fd()),
        dmabuf_fds[3].as_ref().map(|fd| fd.as_fd()),
    ];

    let pitches = fb_info.pitches().map(i32::try_from);
    let pitches: [i32; 4] = transpose_slice(pitches)?;

    let offsets = [0i32; 4];
    let num_planes: u32 = dmabuf_fds.iter().filter(|opt| opt.is_some()).count().try_into()?;
    let (width, height) = fb_info.size();

    let gbm_bo = device
        .import_buffer_object_from_dma_buf_with_modifiers::<()>(
            num_planes,
            borrowed_dmabuf_fds,
            width,
            height,
            fb_info.pixel_format(),
            gbm::BufferObjectFlags::RENDERING,
            pitches,
            offsets,
            fb_info.modifier().unwrap_or(gbm::Modifier::Linear),
        )
        .with_context(|| format!("failed to import BO from DMA-BUFs {dmabuf_fds:?}"))?;

    let width = usize::try_from(width)?;
    save_as_bmp(
        output_path,
        &gbm_bo_read_pixels(device, &gbm_bo, bytes_per_pixel)
            .with_context(|| format!("failed to read pixels of framebuffer {fb_handle:?}"))?,
        width,
        fb_info.pixel_format(),
    )
    .with_context(|| {
        format!("failed to save framebuffer {:?} to {}", fb_handle, output_path.display())
    })?;
    Ok(())
}

// Capture the current contents of all DRM displays associated with a DRM device `device_path`, and
// save each to a separate file inside `output_directory`.
fn screencap_device(device_path: &Path, output_directory: &Path) -> Result<()> {
    let device = Card::open(device_path)
        .with_context(|| format!("failed to open drm device {}", device_path.display()))?;
    let device = gbm::Device::new(device)
        .with_context(|| format!("failed to create gbm device for {}", device_path.display()))?;
    device.set_client_capability(drm::ClientCapability::UniversalPlanes, true).with_context(
        || format!("failed to enable universal planes capability on {}", device_path.display()),
    )?;

    let plane_handles = device
        .plane_handles()
        .with_context(|| format!("failed to list planes for {}", device_path.display()))?;
    for (idx, handle) in plane_handles.into_iter().enumerate() {
        let plane = device.get_plane(handle).with_context(|| {
            format!("failed to get plane {:?} for {}", handle, device_path.display())
        })?;
        if let Some(fb_handle) = plane.framebuffer() {
            let path = PathBuf::from(format!(
                "{}/screenshot_{}_{}_{}.bmp",
                output_directory.display(),
                device_path.file_name().unwrap().to_string_lossy(),
                idx,
                SystemTime::now().duration_since(UNIX_EPOCH)?.as_micros(),
            ));
            match save_framebuffer(&device, &path, fb_handle) {
                Ok(_) => println!("{}", path.display()),
                Err(e) => eprintln!("failed to write {}: {}", path.display(), e),
            }
        }
    }

    Ok(())
}

/// Capture screenshots of connected displays as bitmap files.
///
/// Only displays connected to a GPU represented by a given DRM device are saved (usually, there is
/// just a single one).
///
/// Path of each saved screenshot will be printed to standard output.
#[derive(Parser)]
#[command(long_about)]
struct Cli {
    /// Path to a DRM device representing the GPU to capture screenshots from.
    #[arg(short, long, default_value = "/dev/dri/card0")]
    pub device: PathBuf,
    /// Path to a directory to save the screenshots in.
    #[arg(short, long, default_value = "/data/local/tmp/")]
    pub output_dir: PathBuf,
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    screencap_device(&cli.device, &cli.output_dir)
        .with_context(|| format!("failed to screencap device {}", cli.device.display()))?;

    Ok(())
}
