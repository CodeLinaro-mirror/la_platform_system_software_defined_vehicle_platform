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

//! Integration tests for tracing in SDV images.

use anyhow::{anyhow, ensure, Context, Result};
use nix::sys::signal::{self, Signal};
use nix::unistd::Pid;
use std::fs;
use std::io;
use std::io::Write;
use std::process::Child;
use std::process::Command;
use std::process::Output;
use std::process::Stdio;

/// Starts trace collection using the test config, writing the trace into `trace_fname`.
/// Returns an error if spawning the process fails. You need to wait and check the status to see if
/// tracing itself was successful.
fn spawn_perfetto_trace(config_txt_fname: &str, trace_fname: &str) -> Result<Child> {
    Command::new("perfetto")
        .arg("--config")
        .arg(config_txt_fname)
        // Using --txt is not recommended in Perfetto docs because it's not a stable API.
        // However, to convert our textproto into binary during the build (with `aprotoc --encode`)
        // we'd need to specify the path to Perfetto trace_config.proto - it is in the Perfetto
        // folder and not exposed outside directly.
        // The fields we use in the config appear to be stable enough (similar sample configs not
        // broken in ~years), but we can reevaluate if anything breaks.
        .arg("--txt")
        .arg("--out")
        .arg(trace_fname)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .context("Failed to spawn Perfetto trace collector")
}

/// Get the count of slices called `slice_name` in `trace_fname` by running a trace processor query.
fn get_slice_count(trace_fname: &str, slice_name: &str) -> Result<u32> {
    let query = format!("SELECT COUNT(*) AS count FROM slice WHERE name = \"{slice_name}\"");

    // We write the query into the test folder, it will be cleaned up by the test runner.
    let query_fname = format!("query-{}.sql", rand_suffix());
    fs::write(&query_fname, query)
        .context(format!("Failed to write a query into {query_fname}"))?;
    let _query_guard = make_file_deleter(&query_fname);

    let output = Command::new("./trace_processor_shell")
        .arg("--query-file")
        .arg(&query_fname)
        .arg(trace_fname)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .context("Failed to run trace_processor_shell")?;

    print_and_check_output("trace_processor_shell", &output)?;

    let mut out_lines = std::str::from_utf8(&output.stdout)
        .context("Failed to convert trace processor output to string")?
        .lines();

    ensure!(out_lines.next() == Some("\"count\""));

    let event_count: u32 = out_lines
        .next()
        .ok_or(anyhow!("Expected a line with event count"))?
        .parse()
        .context("Failed to parse the event count")?;

    ensure!(out_lines.next() == None);

    Ok(event_count)
}

/// Prints the output of a process and checks that its' return status was a success.
/// `proc_name` is only used for a log message and doesn't have to be the actual process name.
fn print_and_check_output(proc_name: &str, output: &Output) -> Result<()> {
    println!("-----------------------");
    println!("{} status: {}", proc_name, output.status);
    println!("stdout:");
    if output.stdout.is_empty() {
        println!("(empty)");
    } else {
        io::stdout().write_all(&output.stdout).unwrap();
    }
    println!("stderr:");
    if output.stderr.is_empty() {
        println!("(empty)");
    } else {
        io::stdout().write_all(&output.stderr).unwrap();
    }
    println!("-----------------------");
    ensure!(output.status.success(), "{} returned an error", proc_name);

    Ok(())
}

struct FileDeleterGuard {
    filepath: String,
}

impl Drop for FileDeleterGuard {
    fn drop(&mut self) {
        match std::fs::remove_file(&self.filepath) {
            Ok(()) => {
                println!("Cleanup: deleted {}", self.filepath);
            }
            Err(err) => {
                println!("Cleanup: did not delete {} ({})", self.filepath, err);
            }
        }
    }
}

/// Returns a guard that attempts to delete the specified file when dropped.
/// The guard does not panic if the file cannot be deleted.
fn make_file_deleter(filepath: &str) -> FileDeleterGuard {
    FileDeleterGuard { filepath: filepath.to_string() }
}

/// Returns a short random string.
fn rand_suffix() -> String {
    // u32 formatted as a hexadecimal number is good enough for randomness.
    format!("{:x}", rand::random::<u32>())
}

/// Stops Perfetto with SIGTERM and checks the exit status.
fn stop_and_check_perfetto(perfetto_child: Child) -> Result<()> {
    signal::kill(Pid::from_raw(perfetto_child.id().try_into()?), Signal::SIGTERM)
        .context("Failed to kill Perfetto")?;
    let perfetto_output =
        perfetto_child.wait_with_output().context("Failed to wait for Perfetto output")?;
    print_and_check_output("perfetto", &perfetto_output)?;

    Ok(())
}

/// Copies the test Perfetto config into an appropriate folder and returns the path to it.
fn copy_tracing_cfg_into_perfetto_dir() -> Result<String> {
    // Perfetto can only use configs from `/data/misc/perfetto-configs/`.
    let config_txt_fname =
        format!("/data/misc/perfetto-configs/perfetto_test_cfg-{}.pbtx", rand_suffix());
    std::fs::copy("perfetto_test_cfg.pbtx", &config_txt_fname)
        .context(format!("Failed to copy perfetto_test_cfg.pbtx into {config_txt_fname}"))?;
    println!("Copied the test Perfetto config to {config_txt_fname}");

    Ok(config_txt_fname)
}

/// Returns a path with randomized filename to write a Perfetto trace to.
fn make_trace_file_path(test_suffix: &str) -> String {
    // Perfetto can only record traces into `/data/misc/perfetto-traces/`.
    format!(
        "/data/misc/perfetto-traces/trace-integration-test-{}-{}.pftrace",
        test_suffix,
        rand_suffix()
    )
}

fn run_process_and_collect_trace(proc_name: &str, trace_fname: &str) -> Result<FileDeleterGuard> {
    // First we prepare the config for Pefetto.
    let config_txt_fname = copy_tracing_cfg_into_perfetto_dir()?;
    let _config_guard = make_file_deleter(&config_txt_fname);

    // Tests run in parallel in different processes, so we need to serialize tracing.
    let lock = named_lock::NamedLock::create("sdv_tracing_integration_test_trace_process")
        .context("Failed to create named lock")?;
    let _guard = lock.lock()?;

    // Now we start the trace.
    println!("Recording a Perfetto trace into {trace_fname}");
    let perfetto_child = spawn_perfetto_trace(&config_txt_fname, trace_fname)?;

    // Clean up the trace file after we're done.
    // The file is not guaranteed to be created if tracing fails but it's okay - the guard will not
    // panic.
    let trace_guard = make_file_deleter(trace_fname);

    // Run a sample that contains tracing events.
    let traceable_child = Command::new(format!("./{proc_name}"))
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .context(format!("Failed to spawn {proc_name}"))?;

    // Wait+check the traceable and Perfetto.
    let output =
        traceable_child.wait_with_output().context("Failed to wait for traceable output")?;
    print_and_check_output(proc_name, &output)?;

    stop_and_check_perfetto(perfetto_child)?;

    Ok(trace_guard)
}

// Do not use `assert` or `expect` in the test because on Android panic aborts and we need
// destructors to run to clean up temp files.
#[test]
fn trace_collected_from_cpp_instrumentation() -> Result<()> {
    let trace_fname = make_trace_file_path("cpp");
    let _trace_guard = run_process_and_collect_trace("sdv_cpp_traceable_for_tests", &trace_fname)?;
    ensure!(get_slice_count(&trace_fname, "SDV tracing integration test: C++ traceable")? > 0);
    Ok(())
}

#[test]
fn trace_collected_from_rust_instrumentation() -> Result<()> {
    let trace_fname = make_trace_file_path("rust");
    let _trace_guard = run_process_and_collect_trace("sdv_rust_traceable_for_tests", &trace_fname)?;
    ensure!(get_slice_count(&trace_fname, "SDV tracing integration test: Rust traceable")? > 0);
    Ok(())
}

#[test]
fn trace_not_collected_from_disabled_rust_instrumentation() -> Result<()> {
    let trace_fname = make_trace_file_path("rust-tracing-off");
    let _trace_guard =
        run_process_and_collect_trace("sdv_rust_traceable_for_tests_tracing_off", &trace_fname)?;
    ensure!(get_slice_count(&trace_fname, "SDV tracing integration test: Rust traceable")? == 0);
    Ok(())
}
