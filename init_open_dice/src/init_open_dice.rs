// Copyright 2024 Google LLC

//! Init open-dice is responsible for consuming and wiping the content of the open-dice device
//! which contains the DICE chain and CDI secrets of the Android high level operating system, and
//! pass it to Service Discovery.

use anyhow::Result;
use dice_chain_verifier::verify_sdv_dice_chain_cbor;
use open_dice_driver::DiceDriver;
use std::path::Path;

struct SimpleLogger;
static LOGGER: SimpleLogger = SimpleLogger;
static DEVICE_PATH: &str = if cfg!(feature = "from_file") {
    "/product/etc/sample_dice_handover_file"
} else {
    "/dev/open-dice0"
};

impl log::Log for SimpleLogger {
    fn enabled(&self, _metadata: &log::Metadata) -> bool {
        true
    }

    fn log(&self, record: &log::Record) {
        std::println!("init open-dice: {} - {}", record.level(), record.args());
    }

    fn flush(&self) {}
}

fn main() -> Result<()> {
    println!("init open-dice started");

    // logd is not available when init_open_dice is run, so it logs to stdio which is redirected to
    // kmesg in the init service configuration.
    log::set_logger(&LOGGER)?;
    log::set_max_level(log::LevelFilter::Info);
    log::info!("init open-dice logger initialized");

    let res = DiceDriver::new(Path::new(&DEVICE_PATH));
    let dice_driver = match res {
        Ok(dice_driver) => dice_driver,
        Err(e) => {
            log::error!("Failed to open and parse {DEVICE_PATH}: {e:?}");
            return Err(e);
        }
    };
    log::info!("{DEVICE_PATH} successfully parsed");

    match verify_sdv_dice_chain_cbor(dice_driver.dice_artifacts().dice_chain()) {
        Ok(()) => log::info!("DICE chain successfully verified"),
        Err(e) => log::error!("Failed to verify the DICE chain: {e:?}"),
    }

    match dice_driver.wipe() {
        Ok(()) => (),
        Err(e) => {
            log::error!("Failed to wipe {DEVICE_PATH}: {e:?}");
            return Err(e);
        }
    };
    log::info!("{DEVICE_PATH} wiped");
    Ok(())
}
