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

use anyhow::{anyhow, ensure};
use std::process::Command;

/// This device test verifies that the vvmtruststore block device exists. In case of Cuttlefish,
/// this means that Cuttlefish was instrumented with the correct arguments to have the
/// vvmtruststore image.
/// WARNING: passing this test is NOT an SDV platform requirement, but specific to the Cuttlefish
/// implementation.
// TODO: b/371919385 - the test case is ignored until there's real vvmtruststore partition support
//       on CI. To force run the test case locally, execute:
//
// atest vvmtruststore_partition_testmint_test -- \
//   --test-arg com.android.tradefed.testtype.rust.RustBinaryTest:native-test-flag:--include-ignored
#[test]
#[ignore]
fn vvmtruststore_block_device_exists() {
    assert!(std::path::Path::new("/dev/block/by-name/vvmtruststore").exists());
}

/// A file entry returned by the ls command. Includes `.` and `..`.
#[derive(PartialEq, Debug)]
struct LsFile {
    name: String,
    selinux_label: String,
}

#[derive(PartialEq, Debug)]
struct LsFiles {
    files: Vec<LsFile>,
}

const EMPTY_LS_FILES: LsFiles = LsFiles { files: vec![] };

impl LsFiles {
    fn filter_out_file_names(self, file_names: &[&str]) -> LsFiles {
        LsFiles {
            files: self
                .files
                .into_iter()
                .filter(|file| !file_names.contains(&file.name.as_str()))
                .collect::<Vec<_>>(),
        }
    }

    fn contains_file_with_name(&self, file_name: &str) -> bool {
        self.files.iter().any(|file| file.name == file_name)
    }
}

/// Returns the files on the /vvmtruststore partition along with their SELinux labels
fn vvmtruststore_files() -> anyhow::Result<LsFiles> {
    // Executing ls -aZm /vvmtruststore where
    // -a: returns all entries, including hidden, `.`, and `..`
    // -Z: includes the SELinux labels
    // -m: returns the entries in a single line, comma-separated, so they are easy to process. For
    //     example: "u:object_r:vvmtruststorefs:s0 ., u:object_r:rootfs:s0          .."
    let ls_output = Command::new("ls").arg("-aZm").arg("/vvmtruststore").output()?;
    let out_line = std::str::from_utf8(&ls_output.stdout)?
        .lines()
        .next()
        .ok_or(anyhow!("Failed to list folder content"))?;

    let mut files = vec![];
    for entry in out_line.split(",") {
        // each comma-separated file entry contains the selinux label and the file name separated by whitespaces.
        let entry = entry.split_whitespace().collect::<Vec<_>>();
        ensure!(entry.len() == 2, "Unexpected ls entry: {entry:?}");
        files.push(LsFile { name: entry[1].to_string(), selinux_label: entry[0].to_string() })
    }
    Ok(LsFiles { files })
}

#[test]
fn vvmtruststore_only_contains_expected_files() -> anyhow::Result<()> {
    let files = vvmtruststore_files()?;

    let expected_files = [
        "..",
        ".",
        "lost+found", // This directory is there on all real partitions
        "uds_certs",
        "uds_pubs",
    ];
    let unexpected_files = files.filter_out_file_names(&expected_files);

    assert_eq!(unexpected_files, EMPTY_LS_FILES);

    Ok(())
}

#[test]
fn vvmtruststore_is_fully_provisioned() -> anyhow::Result<()> {
    let files = vvmtruststore_files()?;

    let missing_provisioned_files = vec!["uds_pubs", "uds_certs"]
        .into_iter()
        .filter(|file_name| !files.contains_file_with_name(file_name))
        .collect::<Vec<&str>>();

    assert_eq!(missing_provisioned_files, Vec::<&str>::new());

    Ok(())
}

// TODO: b/371919385 - the test case is ignored until there's real vvmtruststore partition support
//       on CI. To force run the test case locally, execute:
//
// atest vvmtruststore_partition_testmint_test -- \
//   --test-arg com.android.tradefed.testtype.rust.RustBinaryTest:native-test-flag:--include-ignored
#[test]
#[ignore]
fn vvmtruststore_has_the_correcty_selinux_labels() -> anyhow::Result<()> {
    for file in vvmtruststore_files()?.files {
        match file.name.as_str() {
            // The SELinux label of the parent directory doesn't concern this test.
            ".." => (),
            // The label of the /vvmtruststore directory itself
            "." => assert_eq!(file.selinux_label, "u:object_r:vvmtruststorefs:s0"),
            "uds_pubs" => assert_eq!(file.selinux_label, "u:object_r:uds_pubs_file:s0"),
            "uds_certs" => assert_eq!(file.selinux_label, "u:object_r:uds_certs_file:s0"),
            // Everything else receives the default vvmtruststorefs label
            _ => assert_eq!(file.selinux_label, "u:object_r:vvmtruststorefs:s0"),
        }
    }

    Ok(())
}
