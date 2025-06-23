// Copyright 2024 Google LLC
//! Sample OEM Partition Update Client that invokes the OEM Partition Updater.
//!
//! NOT FOR PRODUCTION USE

use clap::{Parser, Subcommand};
use sdv_oem_updater::OemUpdater;
use std::error::Error;
use std::fs::{read_to_string, OpenOptions};
use std::io::Write;
use std::path::PathBuf;

#[derive(Parser, Debug)]
struct OemPartitionUpdateClient {
    #[clap(subcommand)]
    command: Commands,
}

#[derive(Subcommand, Debug)]
enum Commands {
    /// Prepares the update. Returns a writable path for update data.
    Prepare,
    /// Activates the update. Requires a reboot afterwards.
    Activate,
    /// Rollback a pending update
    Rollback,
    /// Commit a pending update
    Commit,
    /// Get the current oem slot.
    GetCurrentSlot,
    /// Get the active oem slot.
    GetActiveSlot,
    /// Get the current update state.
    GetCurrentState,
    /// Write some sample update data to the writable update path.
    WriteUpdatePayload {
        #[clap(value_parser)]
        data: String,
        #[clap(value_parser)]
        file_path: PathBuf,
    },
    /// Read the update data from /oem.
    ReadUpdatePayload {
        #[clap(value_parser)]
        file_path: PathBuf,
    },
}

fn main() -> Result<(), Box<dyn Error>> {
    let oem_updater = OemUpdater::get_instance()?;
    let client = OemPartitionUpdateClient::parse();
    match client.command {
        Commands::Prepare => {
            let result = oem_updater.prepare()?;
            println!("Prepare result: {}", result.display());
            Ok(())
        }
        Commands::Activate => Ok(oem_updater.activate()?),
        Commands::Rollback => Ok(oem_updater.rollback()?),
        Commands::Commit => Ok(oem_updater.commit()?),
        Commands::GetCurrentSlot => {
            let slot = oem_updater.get_current_slot()?;
            println!("Current slot: {:?}", slot);
            Ok(())
        }
        Commands::GetActiveSlot => {
            let slot = oem_updater.get_active_slot()?;
            println!("Active slot: {:?}", slot);
            Ok(())
        }
        Commands::GetCurrentState => {
            let current_state = oem_updater.get_current_state()?;
            println!("Current update state: {:?}", current_state);
            Ok(())
        }
        Commands::WriteUpdatePayload { data, file_path } => {
            let mut file = OpenOptions::new()
                .write(true)
                .create(true)
                .truncate(true)
                .open(file_path.clone())?;
            writeln!(file, "{}", data)?;
            println!("Sample data: {} written to {}", data, file_path.display());
            Ok(())
        }
        Commands::ReadUpdatePayload { file_path } => {
            let output = read_to_string(file_path.clone())?;
            println!("Update payload read from {}: {}", file_path.display(), output);
            Ok(())
        }
    }
}
