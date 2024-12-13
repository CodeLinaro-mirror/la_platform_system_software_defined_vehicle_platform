// Copyright 2024 Google LLC

//! Init open-dice is responsible for consuming and wiping the content of the open-dice device
//! which contains the DICE chain and CDI secrets of the Android high level operating system, and
//! pass it to Service Discovery.

use anyhow::{Context, Result};
use google_sdv_init_open_dice::aidl::google::sdv::init_open_dice::IDiceChainProvider::{
    BnDiceChainProvider, BpDiceChainProvider, IDiceChainProvider,
};
use google_sdv_init_open_dice::binder;
use open_dice_driver::DiceDriver;
use rustutils::system_properties;
use std::path::PathBuf;
mod dice_chain_provider;
use dice_chain_provider::DiceChainProvider;

mod simple_logger;
use simple_logger::LOGGER;

/// Returns the path to the file in /product/etc/ which is specified in the command line argument
/// to store the SDV DICE handover.
/// The file must be located in /product/etc/, thus, in the command line argument, only the
/// filename of the handover file is specified.
#[cfg(feature = "from_file")]
fn get_device_path() -> Result<PathBuf> {
    use anyhow::{anyhow, bail};
    use std::path::Path;
    let file_name = std::env::args().nth(1).ok_or_else(|| {
        anyhow!("The DICE handover file name must be passed in as a command line argument")
    })?;
    // Making sure that the file_name_argument only contains a valid file name and not a file path.
    if file_name
        != Path::new(&file_name)
            .file_name()
            .and_then(|s| s.to_str())
            .ok_or_else(|| anyhow!("Invalid handover file name: {file_name}"))?
    {
        bail!("Invalid DICE handover file name: {file_name}");
    }

    #[cfg(init_open_dice_vendor)]
    const HANDOVER_DIR: &str = "/vendor/etc/";

    #[cfg(not(init_open_dice_vendor))]
    const HANDOVER_DIR: &str = "/product/etc/";

    Ok(PathBuf::from(HANDOVER_DIR).join(file_name))
}

/// Returns a hard-coded path to the real open-dice device
#[cfg(not(feature = "from_file"))]
fn get_device_path() -> Result<PathBuf> {
    Ok(PathBuf::from("/dev/open-dice0"))
}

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
        Err(e) => log::error!("{:#}", e),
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

    // Don't try to wipe when reading the SDV DICE handover from a regular, read-only, file.
    if !cfg!(feature = "from_file") {
        dice_driver.wipe().context("Failed to wipe open-dice device")?;
        log::info!("open-dice device wiped");
    }

    system_properties::write(PROP_DEVICE_WIPED, "true")
        .with_context(|| format!("Failed to write {PROP_DEVICE_WIPED} system property"))?;

    let dice_chain_provider_binder =
        BnDiceChainProvider::new_binder(dice_chain_provider, binder::BinderFeatures::default());
    let service_identifier =
        <BpDiceChainProvider as IDiceChainProvider>::get_descriptor().to_owned() + "/default";
    binder::add_service(&service_identifier, dice_chain_provider_binder.as_binder())
        .with_context(|| format!("Failed to register {service_identifier}"))?;
    binder::ProcessState::join_thread_pool();

    Ok(())
}
