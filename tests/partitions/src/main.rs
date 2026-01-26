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

use anyhow::{anyhow, bail, Result};
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};

struct Mount {
    mount_point: PathBuf,
    options: Vec<String>,
}

impl Mount {
    fn list_all() -> Result<Vec<Mount>> {
        let file = File::open("/proc/mounts")?;
        BufReader::new(file)
            .lines()
            .map(|line| {
                let line = line?;
                let elements: Vec<_> = line.split(' ').collect();
                match elements[..] {
                    [_device, mount_point, _fs_type, options, ..] => {
                        let mount_point = Path::new(mount_point).to_path_buf();
                        let options: Vec<_> = options.split(',').map(String::from).collect();
                        Ok(Mount { mount_point, options })
                    }
                    _ => bail!("unexpected /proc/mounts format: {}", line),
                }
            })
            .collect()
    }

    fn from_mount_point(mount_point: impl AsRef<Path>) -> Result<Mount> {
        Self::list_all()?
            .into_iter()
            .find(|m| m.mount_point == mount_point.as_ref())
            .ok_or_else(|| anyhow!("no partition is mounted on {}", mount_point.as_ref().display()))
    }
}

#[test]
fn system_partition_exists() {
    // system partition is mounted as the root directory
    Mount::from_mount_point("/").unwrap();
    // trailing / means we're checking it's specifically a directory
    assert!(std::fs::exists("/system/").unwrap());
}

#[test]
fn system_partition_is_read_only() {
    let mount = Mount::from_mount_point("/").unwrap();
    assert!(mount.options.contains(&"ro".to_owned()))
}

#[test]
fn system_ext_partition_exists() {
    Mount::from_mount_point("/system_ext").unwrap();
}

#[test]
fn system_ext_partition_is_read_only() {
    let mount = Mount::from_mount_point("/system_ext").unwrap();
    assert!(mount.options.contains(&"ro".to_owned()))
}

#[test]
fn vendor_partition_exists() {
    Mount::from_mount_point("/vendor").unwrap();
}

#[test]
fn vendor_partition_is_read_only() {
    let mount = Mount::from_mount_point("/vendor").unwrap();
    assert!(mount.options.contains(&"ro".to_owned()))
}

#[test]
fn product_partition_exists() {
    Mount::from_mount_point("/product").unwrap();
}

#[test]
fn product_partition_is_read_only() {
    let mount = Mount::from_mount_point("/product").unwrap();
    assert!(mount.options.contains(&"ro".to_owned()))
}

#[test]
fn data_partition_exists() {
    Mount::from_mount_point("/data").unwrap();
}

#[test]
fn data_partition_is_writable() {
    let mount = Mount::from_mount_point("/data").unwrap();
    assert!(mount.options.contains(&"rw".to_owned()))
}

#[test]
fn metadata_partition_exists() {
    Mount::from_mount_point("/metadata").unwrap();
}

#[test]
fn metadata_partition_is_writable() {
    let mount = Mount::from_mount_point("/metadata").unwrap();
    assert!(mount.options.contains(&"rw".to_owned()))
}
