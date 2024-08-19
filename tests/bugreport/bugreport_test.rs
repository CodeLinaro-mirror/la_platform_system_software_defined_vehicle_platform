// Copyright 2024 Google LLC

use anyhow::{Context, Result};
use std::{path::Path, process::Command};

const BUGREPORTS_DIRECTORY: &str = "/data/local/tmp/bugreports";
const BUGREPORTZ_COMMAND: &str = "bugreportz";

/// Creates a bugreport by calling bugreportz on the device
fn create_bugreport() -> Result<()> {
    let mut child_process = Command::new(BUGREPORTZ_COMMAND)
        .spawn()
        .context(format!("Failed to spawn {BUGREPORTZ_COMMAND}"))?;

    child_process.wait().context("Failed to wait for {BUGREPORTZ_COMMAND}")?;

    Ok(())
}

/// Remove the bugreports directory along with any the pre-existing bugreports.
fn clear_bugreports() -> Result<()> {
    println!("Removing {BUGREPORTS_DIRECTORY}");
    if !Path::new(BUGREPORTS_DIRECTORY).exists() {
        return Ok(());
    }
    std::fs::remove_dir_all(BUGREPORTS_DIRECTORY)
        .context(format!("Could not remove {BUGREPORTS_DIRECTORY}"))
}

/// Returns whether a bugreport zip archive exist within the BUGREPORTS_DIRECTORY
fn bugreport_zip_exists() -> Result<bool> {
    for entry in
        std::fs::read_dir(BUGREPORTS_DIRECTORY).context("Could not read {BUGREPORTS_DIRECTORY}")?
    {
        let path = entry?.path();
        let extension = path.extension();
        if let Some(extension_str) = extension.and_then(|osstr| osstr.to_str()) {
            if extension_str.to_lowercase() == "zip" {
                return Ok(true);
            }
        }
    }

    Ok(false)
}

#[test]
fn bugreportz_creates_bugreport() -> Result<()> {
    clear_bugreports()?;

    create_bugreport()?;

    let bugreport_created = bugreport_zip_exists()?;
    assert!(bugreport_created);

    Ok(())
}
