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

use anyhow::{ensure, Context, Result};
use std::{collections::HashSet, process::Command};

/// Runs a test app that crashes. Exits when the run is finised.
fn run_crashable() -> Result<()> {
    let proc_name = "sdv_crashable_for_tests";

    let mut crashable_child = Command::new(format!("./{proc_name}"))
        .spawn()
        .context(format!("Failed to spawn {proc_name}"))?;

    crashable_child.wait().context("Failed to wait for crashable")?;

    Ok(())
}

/// Returns a set of tombstone files in /data/tombstones.
/// Tombstone files considered to be files with names starting with "tombstone_".
fn get_tombstones() -> Result<HashSet<std::path::PathBuf>> {
    let mut files = HashSet::new();

    for entry in std::fs::read_dir("/data/tombstones").context("Could not read /data/tombstones")? {
        let path = entry?.path();
        let fname = path.file_name();
        if let Some(fname_osstr) = fname {
            if fname_osstr.to_str().unwrap().starts_with("tombstone_") {
                files.insert(path);
            }
        }
    }

    Ok(files)
}

/// Clears the tombstone files in /data/tombstones.
fn clear_tombstones() -> Result<()> {
    for path in get_tombstones()? {
        if std::fs::metadata(&path)
            .context(format!("Could not get metadata for {}", path.display()))?
            .is_file()
        {
            std::fs::remove_file(&path).context(format!("Could not remove {}", path.display()))?;
        }
    }
    Ok(())
}

#[test]
fn tombstone_collected_on_crash() -> Result<()> {
    println!("Clearing /data/tombstones");
    clear_tombstones()?;

    // Just in case something has created a tombstone, collect the list before we run the crashable.
    let tombstones_before = get_tombstones()?;
    if !tombstones_before.is_empty() {
        println!("Present tombstones:");
        for t in tombstones_before.iter() {
            println!("{}", t.display());
        }
    }

    // The crashable should crash (naturally) and produce a tombstone.
    println!("Running sdv_crashable_for_tests");
    run_crashable()?;

    // Look at the tombstones and see which ones are new.
    let tombstones_after = get_tombstones()?;
    let new_tombstones = tombstones_after.difference(&tombstones_before);

    // Check that we have at least one new file and that there are no zero-sized files (which would
    // indicate a write failure).
    let mut has_new_tombstone = false;
    for t in new_tombstones {
        let fsize = std::fs::metadata(t)
            .context(format!("Could not get metadata for {}", t.display()))?
            .len();
        println!("Found tombstone: {}, size = {}", t.display(), fsize);
        ensure!(fsize > 0, "Tombstone file is empty");
        has_new_tombstone = true;
    }
    ensure!(has_new_tombstone, "No tombstone was created");

    Ok(())
}
