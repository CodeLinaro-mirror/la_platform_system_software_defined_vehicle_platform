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

//! Low-level APIs for platform power management

use anyhow::{anyhow, bail, Result};
use log::{error, info};
use mockall::automock;
use rustutils::android::system_properties;
use std::fs::{File, OpenOptions};
use std::io::prelude::*;
use std::io::Write;
use std::time::{Duration, Instant};

const SYSFS_POWER_STATE_PATH: &str = "/sys/power/state";
const SYSPROP_POWERCTL: &str = "sys.powerctl";

/// The suspend modes that the platform can potentially support
#[derive(Debug, PartialEq)]
pub enum SuspendMode {
    /// Suspend to RAM
    RAM,
    /// Suspned to disk
    DISK,
}

impl SuspendMode {
    /// Create an enumerated type from a label
    pub fn from_label(label: &str) -> Result<SuspendMode> {
        match label {
            "mem" => Ok(SuspendMode::RAM),
            "disk" => Ok(SuspendMode::DISK),
            _ => Err(anyhow!("label not supported")),
        }
    }
    /// Get the label associated with an enumerated type
    pub fn to_label(&self) -> &str {
        match &self {
            SuspendMode::RAM => "mem",
            SuspendMode::DISK => "disk",
        }
    }
}

impl std::fmt::Display for SuspendMode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SuspendMode::RAM => write!(f, "suspend-to-RAM"),
            SuspendMode::DISK => write!(f, "suspend-to-DISK"),
        }
    }
}

/// The system interface for platform power control
pub struct PlatformPowerController {
    sysfs_power_state_path: String,
    sysprop_powerctl: String,
}

impl Default for PlatformPowerController {
    fn default() -> Self {
        Self::new(SYSFS_POWER_STATE_PATH, SYSPROP_POWERCTL)
    }
}

/// The trait definitions for system interface for platform power control
#[automock]
pub trait PlatformPower {
    /// Constructor
    ///
    /// Construct a PlatformPowerController with a custom setup. This is mostly
    /// used for testing. In AAOS-SDV, typically you should just use the default
    /// constructor.
    fn new(path: &str, sysprop: &str) -> Self;

    /// Power off the VM.
    ///
    /// Should be called after the subsystems states are cleaned up. Does not
    /// return in a successful poweroff. Return an error code when the system
    /// fails to power off within the specified timeout.
    fn power_off(&self, timeout_ms: u64) -> Result<()>;

    /// Use sysfs to suspend the VM with optional retry support.
    ///
    /// Specify the suspend to RAM or DISK via `suspend_mode`.
    /// If the attempt to suspend the VM fails, retry every `retry_interval_ms`
    /// ms until `timeout_ms` ms is hit. No retry if timeout_ms is set to zero.
    /// Return Ok when the platform resumes from a successful suspend. Or
    /// return an error code when it fails to suspend.
    fn suspend(&self, mode: &SuspendMode, timeout_ms: u64, retry_interval_ms: u64) -> Result<()>;

    /// Poke sysfs to find the suspend modes that the device kernel thinks
    /// it can support.
    ///
    /// Note that the supportability of a suspend mode also depends on the host,
    /// and thus this API won't be able to tell if a suspend mode is actually
    /// supported by the platform as a whole.
    fn get_supported_suspend_modes(&self) -> Result<Vec<SuspendMode>>;
}

impl PlatformPower for PlatformPowerController {
    fn new(path: &str, sysprop: &str) -> Self {
        Self { sysfs_power_state_path: String::from(path), sysprop_powerctl: String::from(sysprop) }
    }

    fn power_off(&self, timeout_ms: u64) -> Result<()> {
        info!("Start powering off...");
        if let Err(e) = system_properties::write(&self.sysprop_powerctl, "shutdown") {
            error!("Failed to power off: {e}");
            return Err(anyhow!(e));
        }
        std::thread::sleep(Duration::from_millis(timeout_ms));
        Err(anyhow!("Unexpected return from a poweroff!"))
    }

    fn suspend(&self, mode: &SuspendMode, timeout_ms: u64, retry_interval_ms: u64) -> Result<()> {
        let now = Instant::now();
        let data = mode.to_label();
        info!("Start {mode}...");
        loop {
            let mut file = OpenOptions::new().write(true).open(&self.sysfs_power_state_path)?;
            match file.write_all(data.as_bytes()) {
                Ok(_) => return Ok(()),
                Err(e) => {
                    error!("Failed to write {} to {}: {}", data, self.sysfs_power_state_path, e)
                }
            }
            if now.elapsed() > Duration::from_millis(timeout_ms) {
                break;
            }
            std::thread::sleep(Duration::from_millis(retry_interval_ms));
        }
        bail!("Timeout exceeded, failed to suspend!")
    }

    fn get_supported_suspend_modes(&self) -> Result<Vec<SuspendMode>> {
        let mut file = File::open(&self.sysfs_power_state_path)?;
        let mut s = String::new();
        file.read_to_string(&mut s)?;
        let supported_suspend_modes: Vec<SuspendMode> =
            s.split(' ').filter_map(|label| SuspendMode::from_label(label).ok()).collect();
        Ok(supported_suspend_modes)
    }
}
