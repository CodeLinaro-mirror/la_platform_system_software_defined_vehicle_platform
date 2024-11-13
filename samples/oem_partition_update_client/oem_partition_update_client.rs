// Copyright 2024 Google LLC
//! Sample OEM Partition Update Client that invokes the OEM Partition Updater.

use clap::{Parser, Subcommand};
use sdv_oem_updater::OemUpdater;
use std::error::Error;

#[derive(Parser, Debug)]
struct OemPartitionUpdateClient {
    #[clap(subcommand)]
    command: Commands,
}

#[derive(Subcommand, Debug)]
enum Commands {
    /// Prepares the update
    Prepare,
    Activate,
    Rollback,
    Commit,
    GetCurrentSlot,
    GetActiveSlot,
    GetCurrentState,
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
    }
}
