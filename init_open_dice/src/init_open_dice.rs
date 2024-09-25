// Copyright 2024 Google LLC

//! Init open-dice is responsible for consuming and wiping the content of the open-dice device
//! which contains the DICE chain and CDI secrets of the Android high level operating system, and
//! pass it to Service Discovery.

use anyhow::{Context, Result};
use dice_chain_verifier::verify_sdv_dice_chain_cbor;
use google_sdv_init_open_dice::aidl::google::sdv::init_open_dice::IDiceChainProvider::{
    BnDiceChainProvider, BpDiceChainProvider, IDiceChainProvider,
};
use google_sdv_init_open_dice::binder;
use open_dice_driver::DiceDriver;
use rustutils::system_properties;
use std::path::Path;
mod dice_chain_provider;
use dice_chain_provider::DiceChainProvider;

mod simple_logger;
use simple_logger::LOGGER;

static DEVICE_PATH: &str = if cfg!(feature = "from_file") {
    "/product/etc/sample_dice_handover_file"
} else {
    "/dev/open-dice0"
};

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
    let dice_driver = DiceDriver::new(Path::new(&DEVICE_PATH))
        .with_context(|| format!("Failed to open and parse {DEVICE_PATH}"))?;

    log::info!("{DEVICE_PATH} successfully parsed");

    match verify_sdv_dice_chain_cbor(dice_driver.dice_artifacts().dice_chain()) {
        Ok(()) => log::info!("DICE chain successfully verified"),
        Err(e) => log::error!("Failed to verify the DICE chain: {e:?}"),
    }

    let dice_chain_provider = DiceChainProvider {
        android_dice_chain: dice_driver.dice_artifacts().dice_chain().to_vec(),
    };

    // Don't try to wipe when reading the SDV DICE handover from a regular, read-only, file.
    if !cfg!(feature = "from_file") {
        dice_driver.wipe().with_context(|| format!("Failed to wipe {DEVICE_PATH}"))?;
        log::info!("{DEVICE_PATH} wiped");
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
