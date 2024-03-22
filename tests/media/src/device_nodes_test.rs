// Copyright 2024 Google LLC

use std::fs::DirEntry;
use std::os::unix::fs::FileTypeExt;
use std::path::Path;

fn is_device_file_matching_name(entry: &DirEntry, regex: &str) -> bool {
    // We need to use bytes regex because file_name() is OsString, not String so it may not be UTF-8.
    let regex = regex::bytes::Regex::new(regex).expect("invalid regex");
    entry.file_type().expect("failed to get file type").is_char_device()
        && regex.is_match(entry.file_name().as_encoded_bytes())
}

fn list_files(path: &Path) -> Result<Vec<DirEntry>, std::io::Error> {
    std::fs::read_dir(path)?.collect()
}

fn matching_device_exists(dir: &Path, filename_regex: &str) -> bool {
    list_files(dir)
        .unwrap_or_else(|e| panic!("failed to list {}: {}", dir.display(), e))
        .iter()
        .any(|e| is_device_file_matching_name(e, filename_regex))
}

#[test]
fn test_playback_device_exists() {
    // Check if an ALSA playback device (/dev/snd/pcmC*D*c) exists. If this fails, the audio driver
    // did not load correctly.
    assert!(matching_device_exists(Path::new("/dev/snd"), r"^pcmC\d+D\d+p$"));
}

#[test]
fn test_capture_device_exists() {
    // Check if an ALSA capture device (/dev/snd/pcmC*D*c) exists. If this fails, the audio driver
    // did not load correctly.
    assert!(matching_device_exists(Path::new("/dev/snd"), r"^pcmC\d+D\d+c$"));
}

#[test]
fn test_control_device_exists() {
    // Check if an ALSA control device (/dev/snd/controlC*) exists. If this fails, the audio driver
    // did not load correctly.
    assert!(matching_device_exists(Path::new("/dev/snd"), r"^controlC\d+$"));
}

#[test]
fn test_drm_primary_node_exists() {
    // Check if a DRM primary node (/dev/dri/card*) exists. If this fails, the GPU driver did not
    // load correctly.
    // See https://www.kernel.org/doc/html/v6.1/gpu/drm-uapi.html#render-nodes
    assert!(matching_device_exists(Path::new("/dev/dri"), r"^card\d+$"));
}

#[test]
fn test_drm_render_device_exists() {
    // Check if a DRM render node (/dev/dri/renderD*) exists. If this fails, the GPU driver did not
    // load correctly.
    // See https://www.kernel.org/doc/html/v6.1/gpu/drm-uapi.html#render-nodes
    assert!(matching_device_exists(Path::new("/dev/dri"), r"^renderD\d+$"));
}

#[test]
fn test_video_device_exists() {
    // Check if any video device (/dev/video*) exsts. If this fails, both the video driver and
    // v4l2loopback driver did not load correctly.
    assert!(matching_device_exists(Path::new("/dev"), r"^video\d+$"));
}
