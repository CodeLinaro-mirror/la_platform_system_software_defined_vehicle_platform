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

use std::fs::DirEntry;
use std::os::unix::fs::FileTypeExt;
use std::path::{Path, PathBuf};

fn is_device_file_matching_name(entry: &DirEntry, regex: &str) -> bool {
    // We need to use bytes regex because file_name() is OsString, not String so it may not be UTF-8.
    let regex = regex::bytes::Regex::new(regex).expect("invalid regex");
    entry.file_type().expect("failed to get file type").is_char_device()
        && regex.is_match(entry.file_name().as_encoded_bytes())
}

fn list_files(path: &Path) -> Result<Vec<DirEntry>, std::io::Error> {
    std::fs::read_dir(path)?.collect()
}

fn list_matching_devices(dir: &Path, filename_regex: &str) -> Vec<PathBuf> {
    list_files(dir)
        .unwrap_or_else(|e| panic!("failed to list {}: {}", dir.display(), e))
        .into_iter()
        .filter(|entry| is_device_file_matching_name(entry, filename_regex))
        .map(|entry| PathBuf::from(entry.file_name()))
        .collect()
}

fn matching_device_exists(dir: &Path, filename_regex: &str) -> bool {
    !list_matching_devices(dir, filename_regex).is_empty()
}

#[test]
fn test_playback_devices_exist() {
    // Count available ALSA playback devices (/dev/snd/pcmC*D*c). We expect at least 7:
    // - 1 backed by virtio-snd provided by Cuttlefish,
    // - 6 loopback devices.
    // If this fails, the audio driver(s) did not load correctly.
    assert!(list_matching_devices(Path::new("/dev/snd"), r"^pcmC\d+D\d+p$").len() >= 7);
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
