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

mod pm;
use crate::pm::PlatformPower;
use crate::pm::PlatformPowerController;
use crate::pm::SuspendMode;
use rustutils::android::system_properties;
use std::fs;
use std::fs::File;
use std::io::{Read, Write};
use std::time::{Duration, Instant};
use tempfile::NamedTempFile;

#[test]
fn power_off_timeout() {
    let mock_sysprop: &str = "sys.powerctl.mock";
    let mock_controller = PlatformPowerController::new("", mock_sysprop);
    let timeout_ms: u64 = 3000;
    let now = Instant::now();

    // Expect power_off() to return an error due to timeout since we are writing
    // into a mock sysprop instead of the real sysprop that can power off the VM.
    assert!(mock_controller.power_off(timeout_ms).is_err());
    assert!(now.elapsed() > Duration::from_millis(timeout_ms));
    assert_eq!(system_properties::read(mock_sysprop).unwrap(), Some("shutdown".to_string()));
}

#[test]
fn suspend_to_ram_succeed_no_retry() {
    test_suspend(SuspendMode::RAM, 0, 0, false);
}

#[test]
fn suspend_to_disk_succeed_no_retry() {
    test_suspend(SuspendMode::DISK, 0, 0, false);
}

// Without touching the implementation details of suspend(), it is difficult
// to set up a test case where suspend would only work with retries and would
// not work without retries. So we will only test the cases where suspend is
// expected to work or fail consistently, with retry pamareters specified.

#[test]
fn suspend_to_ram_succeed_retry() {
    test_suspend(SuspendMode::RAM, 100, 10, false);
}

#[test]
fn suspend_to_disk_succeed_retry() {
    test_suspend(SuspendMode::DISK, 100, 10, false);
}

#[test]
fn suspend_to_ram_fail_retry() {
    test_suspend(SuspendMode::RAM, 100, 10, true);
}

#[test]
fn suspend_to_disk_fail_retry() {
    test_suspend(SuspendMode::DISK, 100, 10, true);
}

#[test]
fn support_suspend_to_ram() {
    let mut temp_file = NamedTempFile::new().unwrap();
    let mock_sysfs_power_state_path = temp_file.path().to_str().unwrap();
    let mock_controller = PlatformPowerController::new(mock_sysfs_power_state_path, "");
    let mock_content = "freeze mem";
    temp_file.write_all(mock_content.as_bytes()).unwrap();

    let supported_modes = mock_controller.get_supported_suspend_modes().unwrap();

    assert_eq!(supported_modes.len(), 1);
    assert_eq!(supported_modes[0], SuspendMode::RAM);
}

fn test_suspend(mode: SuspendMode, timeout_ms: u64, retry_interval_ms: u64, inject_error: bool) {
    let temp_file = NamedTempFile::new().unwrap();
    let mock_sysfs_power_state_path = temp_file.path().to_str().unwrap();
    let mock_controller = PlatformPowerController::new(mock_sysfs_power_state_path, "");

    if inject_error {
        // Lock the mock sysfs file
        let mut perms = fs::metadata(mock_sysfs_power_state_path).unwrap().permissions();
        perms.set_readonly(true);
        fs::set_permissions(mock_sysfs_power_state_path, perms).unwrap();
        assert!(mock_controller.suspend(&mode, timeout_ms, retry_interval_ms).is_err());
    } else {
        mock_controller.suspend(&mode, timeout_ms, retry_interval_ms).unwrap();
        let mut power_state = String::new();
        let mut f = File::open(mock_sysfs_power_state_path).unwrap();
        f.read_to_string(&mut power_state).unwrap();
        assert_eq!(power_state, mode.to_label());
    }
}
