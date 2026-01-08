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

//! Init open-dice is responsible for consuming and wiping the content of the open-dice device
//! which contains the DICE chain and CDI secrets of the Android high level operating system, and
//! pass it to Service Discovery.

use anyhow::{Context, Result};
use google_sdv_init_open_dice::binder;
use open_dice_driver::DiceDriver;
use rustutils::android::system_properties;
use std::path::PathBuf;
mod dice_chain_provider;
use dice_chain_provider::DiceChainProvider;
mod key_certifier;
use key_certifier::KeyCertifier;

mod simple_logger;
use simple_logger::LOGGER;

/// Returns the path to the file in /product/etc/ which is specified in the command line argument
/// to store the SDV DICE handover.
/// The file must be located in /product/etc/, thus, in the command line argument, only the
/// filename of the handover file is specified.
#[cfg(feature = "from_file")]
mod get_device_path {
    use super::*;

    pub(super) fn get_device_path() -> Result<PathBuf> {
        get_handover_file_path(std::env::args())
    }

    pub(super) fn get_handover_file_path<I>(mut args: I) -> Result<PathBuf>
    where
        I: Iterator<Item = String>,
    {
        use anyhow::{anyhow, bail};
        use std::path::Path;
        let file_name = args.nth(1).ok_or_else(|| {
            anyhow!("The DICE handover file name must be passed in as a command line argument")
        })?;
        // Making sure that the file_name_argument only contains a valid file name and not a file path.
        if file_name
            != Path::new(&file_name)
                .file_name()
                .and_then(|s| s.to_str())
                .ok_or_else(|| anyhow!("Invalid DICE handover file name: {file_name}"))?
        {
            bail!("The DICE handover file name cannot be a path: {file_name}");
        }

        #[cfg(init_open_dice_vendor)]
        const HANDOVER_DIR: &str = "/vendor/etc/";

        #[cfg(not(init_open_dice_vendor))]
        const HANDOVER_DIR: &str = "/product/etc/";

        Ok(PathBuf::from(HANDOVER_DIR).join(file_name))
    }
}

/// Returns a hard-coded path to the real open-dice device
#[cfg(not(feature = "from_file"))]
mod get_device_path {
    use super::*;
    pub(super) fn get_device_path() -> Result<PathBuf> {
        Ok(PathBuf::from("/dev/open-dice0"))
    }
}

use crate::get_device_path::get_device_path;

#[cfg(init_open_dice_vendor)]
const PROP_DEVICE_WIPED: &str = "ro.vendor.init_open_dice.device_wiped";

#[cfg(not(init_open_dice_vendor))]
const PROP_DEVICE_WIPED: &str = "ro.init_open_dice.device_wiped";

fn main() {
    println!("init open-dice started");
    // logd is not available when init_open_dice is run, so it logs to stdio which is redirected to
    // kmesg in the init service configuration.
    log::set_logger(&LOGGER).expect("Failed to set logger");
    log::set_max_level(log::LevelFilter::Info);
    log::info!("init open-dice logger initialized");

    // Use the alternate form (#) to ensure anyhow errors are printed with their cause in
    // the same line, making both context and cause visible in logcat.
    match run() {
        Ok(_) => log::info!("Exiting normally"),
        Err(e) => log::error!("{e:#}"),
    };
}

fn run() -> Result<()> {
    let device_path = get_device_path()?;
    log::info!("open-dice device path is {}", device_path.display());

    let dice_driver =
        DiceDriver::new(&device_path).context("Failed to open and parse open-dice device")?;

    log::info!("open-dice device successfully parsed");

    let dice_chain_provider = DiceChainProvider {
        android_dice_chain: dice_driver.dice_artifacts().dice_chain().to_vec(),
    };

    let key_certifier = KeyCertifier::try_new(
        dice_driver.dice_artifacts().cdi_attest(),
        dice_driver.dice_artifacts().dice_chain(),
    )?;

    // Don't try to wipe when reading the SDV DICE handover from a regular, read-only, file.
    if !cfg!(feature = "from_file") {
        dice_driver.wipe().context("Failed to wipe open-dice device")?;
        log::info!("open-dice device wiped");
    }

    system_properties::write(PROP_DEVICE_WIPED, "true")
        .with_context(|| format!("Failed to write {PROP_DEVICE_WIPED} system property"))?;

    dice_chain_provider.move_service_to_binder()?;
    key_certifier.move_service_to_binder()?;
    binder::ProcessState::join_thread_pool();

    Ok(())
}

#[cfg(all(test, feature = "from_file"))]
mod from_file_tests {
    use super::*;
    use crate::get_device_path::get_handover_file_path;

    #[test]
    fn get_handover_file_path_constructs_path_from_argument() -> anyhow::Result<()> {
        let path =
            get_handover_file_path(["binary_name".to_string(), "arg1".to_string()].into_iter())?;
        assert_eq!(path, PathBuf::from("/product/etc/arg1"));
        Ok(())
    }

    #[test]
    fn get_handover_file_path_fails_on_missing_filename_argument() {
        let err = get_handover_file_path(["binary_name".to_string()].into_iter())
            .expect_err("Must fail on missing file name argument");
        assert!(err.to_string().contains("The DICE handover file name must be passed"));
    }

    #[test]
    fn get_handover_file_path_fails_if_file_name_is_relative_path() {
        let err = get_handover_file_path(
            ["binary_name".to_string(), "relative/path".to_string()].into_iter(),
        )
        .expect_err("Must fail on relative path");
        assert!(err.to_string().contains("The DICE handover file name cannot be a path"));
    }

    #[test]
    fn get_handover_file_path_fails_if_file_name_is_absolute_path() {
        let err = get_handover_file_path(
            ["binary_name".to_string(), "/absolute/path".to_string()].into_iter(),
        )
        .expect_err("Must fail on absolute path");
        assert!(err.to_string().contains("The DICE handover file name cannot be a path"));
    }

    #[test]
    fn get_handover_file_path_fails_if_file_name_is_root() {
        let err = get_handover_file_path(["binary_name".to_string(), "/".to_string()].into_iter())
            .expect_err("Must fail if file name is root");
        assert!(err.to_string().contains("Invalid DICE handover file name"));
    }

    #[test]
    fn get_handover_file_path_fails_if_file_name_is_empty() {
        let err = get_handover_file_path(["binary_name".to_string(), "".to_string()].into_iter())
            .expect_err("Must fail if file name is empty string");
        assert!(err.to_string().contains("Invalid DICE handover file name"));
    }
}
