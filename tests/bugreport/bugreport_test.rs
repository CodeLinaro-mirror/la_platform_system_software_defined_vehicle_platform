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

use anyhow::{anyhow, Context, Result};
use std::{path::Path, path::PathBuf, process::Command};

const BUGREPORTS_DIRECTORY: &str = "/data/local/tmp/bugreports";
const UNZIP_DIRECTORY: &str = "/data/local/tmp/bugreports/unzipped";
const BUGREPORTZ_COMMAND: &str = "bugreportz";

/// Executes a shell command and checks for execution success.
fn execute_shell_command(command: &mut Command) -> Result<()> {
    let output = command.output().context(format!("Failed to execute command: {:?}", command))?;
    if !output.status.success() {
        return Err(anyhow!(
            "{:?} failed with status: {:?}\nstdout: {}\nstderr: {}",
            command,
            output.status,
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        ));
    }
    Ok(())
}

/// Creates a bugreport by calling bugreportz on the device
fn create_bugreport() -> Result<()> {
    execute_shell_command(&mut Command::new(BUGREPORTZ_COMMAND))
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

/// Returns the path to the bugreport zip archive within the BUGREPORTS_DIRECTORY
fn bugreport_zip_path() -> Result<PathBuf> {
    let zip_files: Vec<PathBuf> = std::fs::read_dir(BUGREPORTS_DIRECTORY)
        .context("Could not read {BUGREPORTS_DIRECTORY}")?
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "zip"))
        .collect();

    match zip_files.len() {
        1 => Ok(zip_files.into_iter().next().unwrap()),
        0 => Err(anyhow!("bugreport zip not found")),
        _ => Err(anyhow!("Multiple zip entries found: {:?}", zip_files)),
    }
}

fn unpack_bugreport_text(zip_path: &PathBuf) -> Result<String> {
    // The ziptool is installed as "data_bin" along with the test, so it's location is relative to
    // the test's working directory.
    execute_shell_command(
        Command::new("./ziptool").arg("unzip").arg("-d").arg(UNZIP_DIRECTORY).arg(zip_path),
    )?;

    let mut bugreport_text_filename =
        zip_path.file_stem().context("Bugreport zip has no file stem")?.to_owned();
    bugreport_text_filename.push(".txt");
    let bugreport_text_path = PathBuf::from(UNZIP_DIRECTORY).join(bugreport_text_filename);
    std::fs::read_to_string(bugreport_text_path.clone())
        .context(format!("Could not read bugreport text from {bugreport_text_path:?}"))
}

/// The test generates a single bugreport and does assertions on that, because:
/// 1. it takes quite a lot of time to generate and unpack a bugreport
/// 2. it seems that there's a delay before bugreport can be successfully called again, so the
///    test would have to add some waiting logic, which would add complecity and execution time.
#[test]
fn bugreport_contains_service_dumps() -> Result<()> {
    const SERVICE_NAMES: &[&str] = &[
        "google.sdv.data_tunnel.IAgentService/default",
        "google.sdv.someip_load_indicators.ISomeIpLoadIndicators/default",
        "com.google.sdv.ISdvAgent/someip_broker",
        "google.sdv.service_discovery.discovery.IServiceDiscoveryAgent/default",
        "com.google.sdv.ISdvAgent/orch",
        "google.sdv.lifecycle.ILifecycleManager/default",
        "com.google.sdv.ISdvAgent/hm",
        "com.google.sdv.ISdvAgent/vsidl_provider",
        "com.google.sdv.ISdvAgent/diagnostics",
        "google.sdv.rpc.IRpcAgent/default",
        "google.sdv.vpm.IPowerStateClientApi/default",
        "google.sdv.service_bundles_registry.IRegistry/default",
        "google.sdv.someip.ISomeIpStack/default",
        "google.sdv.telemetry.ITelemetryService/default",
    ];

    clear_bugreports()?;
    create_bugreport()?;
    let bugreport_path = bugreport_zip_path()?;
    let text = unpack_bugreport_text(&bugreport_path)?;

    let mut failures = Vec::new();
    for &service_name in SERVICE_NAMES {
        // Asserting on the prefix of the first line of the dump as well, to verify that the dump
        // is actually there.
        let expected_dump_header =
            format!("DUMP OF SERVICE {service_name}:\nService host process PID");
        if !text.contains(&expected_dump_header) {
            failures.push(format!("Missing dump for service: '{service_name}'"));
        }
    }

    assert_eq!(failures, Vec::<String>::new());

    Ok(())
}
