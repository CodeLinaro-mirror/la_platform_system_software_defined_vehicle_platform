// Copyright 2024 Google LLC
//! Sample OEM Partition Update Client that invokes the OEM Partition Updater.

use clap::{Parser, Subcommand};
use sdv_oem_updater::OemUpdater;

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
}

fn main() {
    let oem_updater = OemUpdater::get_instance();
    let client = OemPartitionUpdateClient::parse();
    match client.command {
        Commands::Prepare => {
            oem_updater.prepare();
        }
        Commands::Activate => {
            oem_updater.activate();
        }
        Commands::Rollback => {
            oem_updater.rollback();
        }
        Commands::Commit => {
            oem_updater.commit();
        }
        Commands::GetCurrentSlot => {
            let slot = oem_updater.get_current_slot();
            println!("Current slot: {:?}", slot);
        }
        Commands::GetActiveSlot => {
            let slot = oem_updater.get_active_slot();
            println!("Active slot: {:?}", slot);
        }
    }
}
