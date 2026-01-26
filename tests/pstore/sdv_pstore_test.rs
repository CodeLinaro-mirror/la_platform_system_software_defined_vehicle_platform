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

#[cfg(test)]
use std::path::Path;

#[test]
fn dev_pmsg0_exists() {
    assert!(Path::new("/dev/pmsg0").exists());
}

#[test]
fn sysfs_pstore_pmsg_has_contents_after_reboot() {
    let contents = std::fs::read("/sys/fs/pstore/pmsg-ramoops-0").unwrap();
    let expected = b"HelloPstore";
    // String defined in AndroidTest.xml
    assert!(
        contents.as_slice().windows(expected.len()).any(|b| b == expected),
        "content: {:?} not found in /sys/fs/pstore/pmsg-ramoops-0:\n{:?}",
        String::from_utf8_lossy(expected),
        String::from_utf8_lossy(&contents)
    );
}

#[test]
fn sysfs_pstore_console_exists() {
    assert!(Path::new("/sys/fs/pstore/console-ramoops-0").exists());
}
