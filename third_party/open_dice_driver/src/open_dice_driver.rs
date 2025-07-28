// Copyright 2022, The Android Open Source Project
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

//! Logic for handling the DICE values and boot operations.

// TODO: b/354858311 - upstream changes and remove this file.

mod dice_artifacts_with_dice_chain;

use anyhow::{bail, Context, Result};
#[cfg(not(feature = "from_file"))]
use byteorder::{NativeEndian, ReadBytesExt};
pub use dice_artifacts_with_dice_chain::DiceArtifactsWithDiceChain;
use diced_open_dice::bcc_handover_parse;
use libc::{c_void, mmap, munmap, MAP_FAILED, MAP_PRIVATE, PROT_READ};
use std::fs;
use std::os::unix::io::AsRawFd;
use std::path::{Path, PathBuf};
use std::ptr::null_mut;
use std::slice;

/// Artifacts that are mapped into the process address space from the driver.
/// Implementation that reads DICE handover from the dice driver.
pub struct DiceDriver<'a> {
    /// Path to the driver character device (e.g. /dev/open-dice0).
    driver_path: PathBuf,
    /// Address of the memory to mmap driver to.
    mmap_addr: *mut c_void,
    /// Size of the mmap.
    mmap_size: usize,
    /// DICE artifacts.
    dice_artifacts: DiceArtifactsWithDiceChain<'a>,
}

impl DiceDriver<'_> {
    /// Expose internal DiceArtifactsWithDiceChain
    pub fn dice_artifacts(&self) -> &DiceArtifactsWithDiceChain {
        &self.dice_artifacts
    }

    /// Creates a new dice driver from the given driver_path.
    pub fn new(driver_path: &Path) -> Result<Self> {
        log::info!("Creating DiceDriver backed by {driver_path:?} driver");

        let mut file = fs::File::open(driver_path).context("Opening driver")?;
        let mmap_size = Self::open_dice_driver_file_size(&mut file)?;
        // SAFETY: It's safe to map the driver as the service will only create a single
        // mapping per process.
        let mmap_addr = unsafe {
            let fd = file.as_raw_fd();
            mmap(null_mut(), mmap_size, PROT_READ, MAP_PRIVATE, fd, 0)
        };
        if mmap_addr == MAP_FAILED {
            bail!("Failed to mmap {:?}", driver_path);
        }
        let mmap_buf =
        // SAFETY: The slice is created for the region of memory that was just
        // successfully mapped into the process address space so it will be
        // accessible and not referenced from anywhere else.
        unsafe { slice::from_raw_parts((mmap_addr as *const u8).as_ref().unwrap(), mmap_size) };
        let dice_artifacts = DiceArtifactsWithDiceChain::from_diced_handover(
            bcc_handover_parse(mmap_buf).context("Failed to parse DICE Handover")?,
        )?;
        Ok(DiceDriver {
            driver_path: driver_path.to_path_buf(),
            mmap_addr,
            mmap_size,
            dice_artifacts,
        })
    }

    #[cfg(not(feature = "from_file"))]
    fn open_dice_driver_file_size(open_dice_file: &mut fs::File) -> Result<usize> {
        open_dice_file.read_u64::<NativeEndian>()?.try_into().context("Reading driver")
    }

    #[cfg(feature = "from_file")]
    fn open_dice_driver_file_size(open_dice_file: &mut fs::File) -> Result<usize> {
        open_dice_file.metadata()?.len().try_into().context("Getting file size")
    }

    /// Wipes the content of the device
    pub fn wipe(self) -> Result<()> {
        // Writing to the device wipes the artifacts. The string is ignored by the driver, but
        // included for documentation.
        fs::write(&self.driver_path, "wipe").context("Wiping driver")
    }
}

impl Drop for DiceDriver<'_> {
    fn drop(&mut self) {
        // SAFETY: All references to the mapped region have the same lifetime as self. Since
        // self is being dropped, so are all the references to the mapped region meaning it's
        // safe to unmap.
        let ret = unsafe { munmap(self.mmap_addr, self.mmap_size) };
        if ret != 0 {
            log::warn!("Failed to munmap ({})", ret);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use diced_open_dice::{DiceArtifacts, OwnedDiceArtifacts};
    use std::io::Write;
    use tempfile::NamedTempFile;

    fn create_test_dice_artifacts() -> Result<OwnedDiceArtifacts> {
        test_dice_artifacts_builder::TestDiceArtifactsBuilder {
            uds: Default::default(),
            additional_leaf_cdi_config_values: vec![],
            component_instance_name: "".to_string(),
            key_algorithm: diced_open_dice::KeyAlgorithm::Ed25519,
        }
        .build()
    }

    fn dice_artifacts_to_cbor(
        dice_artifacts: &OwnedDiceArtifacts,
        include_dice_chain: bool,
    ) -> Result<Vec<u8>> {
        use ciborium::value::Value;
        use coset::CborSerializable;

        const CDI_ATTEST_KEY: i64 = 1;
        const CDI_SEAL_KEY: i64 = 2;
        const DICE_CHAIN_KEY: i64 = 3;

        let mut map_values = vec![
            (
                Value::Integer(CDI_ATTEST_KEY.into()),
                Value::Bytes(dice_artifacts.cdi_attest().to_vec()),
            ),
            (Value::Integer(CDI_SEAL_KEY.into()), Value::Bytes(dice_artifacts.cdi_seal().to_vec())),
        ];

        if include_dice_chain {
            // The DICE chain is stored as a serialized CBOR in the DICE chain field, it must be
            // deserialized first so then the complete handover including the CDI values can be
            // serialized together into CBOR.
            map_values.push((
                Value::Integer(DICE_CHAIN_KEY.into()),
                Value::from_slice(dice_artifacts.bcc().unwrap())?,
            ));
        }

        Value::Map(map_values).to_vec().context("Failed to serailize CBOR")
    }

    fn dice_artifacts_to_cbor_including_dice_chain(
        dice_artifacts: &OwnedDiceArtifacts,
    ) -> Result<Vec<u8>> {
        let include_dice_chain = true;
        dice_artifacts_to_cbor(dice_artifacts, include_dice_chain)
    }

    fn dice_artifacts_to_cbor_excluding_dice_chain(
        dice_artifacts: &OwnedDiceArtifacts,
    ) -> Result<Vec<u8>> {
        let include_dice_chain = false;
        dice_artifacts_to_cbor(dice_artifacts, include_dice_chain)
    }

    #[test]
    fn new_fails_if_device_not_exists_at_path() {
        assert!(DiceDriver::new(&PathBuf::from("/data/local/tmp/no_such_file")).is_err());
    }

    #[test]
    fn new_fails_if_device_path_is_directory() {
        assert!(DiceDriver::new(&PathBuf::from("/data/local/tmp")).is_err());
    }

    #[test]
    fn new_fails_if_device_contains_invalid_handover() -> anyhow::Result<()> {
        let mut invalid_handover = NamedTempFile::new_in("/data/local/tmp")?;
        writeln!(invalid_handover, "invalid handover format")?;
        assert!(DiceDriver::new(invalid_handover.path()).is_err());
        Ok(())
    }

    #[test]
    #[cfg(feature = "from_file")]
    fn parses_dice_artifacts_from_file() -> anyhow::Result<()> {
        let dice_artifacts = create_test_dice_artifacts()?;
        let mut handover_file = NamedTempFile::new_in("/data/local/tmp")?;
        handover_file.write_all(&dice_artifacts_to_cbor_including_dice_chain(&dice_artifacts)?)?;
        writeln!(handover_file, "invalid handover format")?;

        let driver = DiceDriver::new(handover_file.path())?;

        assert_eq!(driver.dice_artifacts().cdi_attest(), dice_artifacts.cdi_attest());
        assert_eq!(driver.dice_artifacts().cdi_seal(), dice_artifacts.cdi_seal());
        assert_eq!(driver.dice_artifacts().dice_chain(), dice_artifacts.bcc().unwrap());
        Ok(())
    }

    #[test]
    fn new_fails_on_missing_dice_chain() -> anyhow::Result<()> {
        let dice_artifacts = create_test_dice_artifacts()?;
        let mut handover_file = NamedTempFile::new_in("/data/local/tmp")?;
        handover_file.write_all(&dice_artifacts_to_cbor_excluding_dice_chain(&dice_artifacts)?)?;
        writeln!(handover_file, "invalid handover format")?;

        assert!(DiceDriver::new(handover_file.path()).is_err());

        Ok(())
    }
}
