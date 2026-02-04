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

//! Constructs sample SDV DICE handovers for testing and validation

use anyhow::{anyhow, Result};
use ciborium::value::Value;
use coset::CborSerializable;
use dice_chain_verifier::SdvConfigValues;
use diced_open_dice::{Cdi, CdiValues, DiceArtifacts, KeyAlgorithm};
use test_dice_artifacts_builder::TestDiceArtifactsBuilder;

/// OwnedSdvDiceArtifacts stores the open profile for DICE artifacts until the Android SDV CDI
/// layer. It consists of
/// 1. The Attestation CDI value
/// 2. The Sealing CDI value
/// 3. The DICE chain
#[derive(Debug)]
pub struct OwnedSdvDiceArtifacts {
    cdi_values: CdiValues,
    dice_chain: Vec<u8>,
}

impl OwnedSdvDiceArtifacts {
    /// Returns the CDI attest
    pub fn cdi_attest(&self) -> &Cdi {
        &self.cdi_values.cdi_attest
    }

    /// Returns the Sealing CDI value
    pub fn cdi_seal(&self) -> &Cdi {
        &self.cdi_values.cdi_seal
    }

    /// Returns the DICE chain
    pub fn dice_chain(&self) -> &[u8] {
        &self.dice_chain
    }

    fn from_owned_dice_artifacts(owned_dice_artifacts: impl DiceArtifacts) -> Result<Self> {
        Ok(OwnedSdvDiceArtifacts {
            cdi_values: CdiValues {
                cdi_attest: *owned_dice_artifacts.cdi_attest(),
                cdi_seal: *owned_dice_artifacts.cdi_seal(),
            },
            dice_chain: owned_dice_artifacts
                .bcc()
                .ok_or_else(|| anyhow!("DICE chain must be present in an SDV DICE handover"))?
                .to_vec(),
        })
    }
}

/// Builder for SdvDiceArtifacts
pub struct SdvDiceArtifactsBuilder {
    /// The Unique Device Secret (UDS).
    pub uds: Cdi,
    /// Configuration values to be used in the Android SDV CDI.
    pub sdv_config_values: SdvConfigValues,
    /// The SDV VM Instance Name.
    /// Will be set as the Component Instance Name of the Android SDV CDI.
    pub vm_instance_name: String,
    /// Key algorithm used for DICE.
    pub key_algorithm: KeyAlgorithm,
}

impl SdvDiceArtifactsBuilder {
    /// Creates a new SdvDiceArtifactsBuilder containing sample values.
    pub fn new_with_sample_values() -> Self {
        Self {
            uds: create_random_uds(),
            sdv_config_values: SdvConfigValues::new_with_sample_values(),
            vm_instance_name: "instance1".to_owned(),
            key_algorithm: KeyAlgorithm::Ed25519,
        }
    }

    /// Set `key_algorithm`.
    pub fn with_key_algorithm(mut self, key_algorithm: KeyAlgorithm) -> Self {
        self.key_algorithm = key_algorithm;
        self
    }

    /// Constructs DICE artifacts from the sample input.
    pub fn build(self) -> Result<OwnedSdvDiceArtifacts> {
        let test_dice_artifacts_builder = TestDiceArtifactsBuilder {
            uds: self.uds,
            additional_leaf_cdi_config_values: self.sdv_config_values.to_value_map(),
            component_instance_name: self.vm_instance_name,
            key_algorithm: self.key_algorithm,
        };
        OwnedSdvDiceArtifacts::from_owned_dice_artifacts(test_dice_artifacts_builder.build()?)
    }
}

/// Returns a random Unique Device Secret (UDS)
pub fn create_random_uds() -> Cdi {
    rand::random::<Cdi>()
}

/// Converts the OwnedDiceArtifacts into the ciborium Value representation
pub fn dice_artifacts_to_value(dice_artifacts: OwnedSdvDiceArtifacts) -> Result<Value> {
    const CDI_ATTEST_KEY: i64 = 1;
    const CDI_SEAL_KEY: i64 = 2;
    const DICE_CHAIN_KEY: i64 = 3;
    Ok(Value::Map(vec![
        (Value::Integer(CDI_ATTEST_KEY.into()), Value::Bytes(dice_artifacts.cdi_attest().to_vec())),
        (Value::Integer(CDI_SEAL_KEY.into()), Value::Bytes(dice_artifacts.cdi_seal().to_vec())),
        // The DICE chain is stored as a serialized CBOR in the DICE chain field, it must be
        // deserialized first so then the complete handover including the CDI values can be
        // serialized together into CBOR.
        (Value::Integer(DICE_CHAIN_KEY.into()), Value::from_slice(dice_artifacts.dice_chain())?),
    ]))
}

#[cfg(test)]
mod tests {
    use super::*;
    use anyhow::Context;
    use dice_chain_verifier::VerifiedSdvDiceChain;
    use diced_open_dice::CDI_SIZE;

    fn serialize_value_to_file(value: Value, path: &str) -> Result<()> {
        // 1) serialize to ciborium map into CBOR
        // 2) write CBOR data into file
        std::fs::write(path, value.to_vec()?.as_slice())?;
        Ok(())
    }

    /// Constructs, serializes into CBOR, and saves a sample SDV DICE handover in a
    /// /data/local/tmp/sample_sdv_dice_handover.raw file.
    #[test]
    fn construct_and_save_sample_dice_handover() -> Result<()> {
        let dice_artifacts = SdvDiceArtifactsBuilder::new_with_sample_values()
            .build()
            .context("could not construct the DICE artifacts")?;

        // Verify the DICE artifacts
        const FULL_ZERO_CDI: Cdi = [0u8; CDI_SIZE];
        assert!(!dice_artifacts.dice_chain().is_empty());
        assert_ne!(dice_artifacts.cdi_attest(), &FULL_ZERO_CDI);
        assert_ne!(dice_artifacts.cdi_seal(), &FULL_ZERO_CDI);

        // Create a ciborium Value::Map from the OwnedDiceArtifacts deserializing the CBOR data in the
        // bcc field
        let dice_artifacts_value = dice_artifacts_to_value(dice_artifacts)?;
        serialize_value_to_file(
            dice_artifacts_value,
            "/data/local/tmp/sample_sdv_dice_handover.raw",
        )
    }

    /// Constructs a sample SDV DICE chain and verifies that it's a valid SDV DICE chain.
    #[test]
    fn constructed_sample_dice_chain_is_a_valid_sdv_dice_chain() -> Result<()> {
        let dice_artifacts = SdvDiceArtifactsBuilder::new_with_sample_values()
            .build()
            .context("could not construct the DICE artifacts")?;
        VerifiedSdvDiceChain::from_cbor(dice_artifacts.dice_chain())
            .context("DICE chain verification failed")?;
        Ok(())
    }

    #[test]
    fn constructing_a_sample_dice_chain_twice_from_the_same_input_gives_the_same_result(
    ) -> Result<()> {
        let vm_instance_name = "some_vm".to_owned();
        let uds = create_random_uds();
        let sdv_config_values = SdvConfigValues::new_with_sample_values();
        let key_algorithm = KeyAlgorithm::Ed25519;
        let dice_artifacts1 = SdvDiceArtifactsBuilder {
            uds,
            sdv_config_values: sdv_config_values.clone(),
            vm_instance_name: vm_instance_name.clone(),
            key_algorithm,
        }
        .build()
        .context("could not construct the DICE artifacts")?;
        let dice_artifacts2 =
            SdvDiceArtifactsBuilder { uds, sdv_config_values, vm_instance_name, key_algorithm }
                .build()
                .context("could not construct the DICE artifacts")?;

        assert_eq!(dice_artifacts1.cdi_seal(), dice_artifacts2.cdi_seal());
        assert_eq!(dice_artifacts1.cdi_attest(), dice_artifacts2.cdi_attest());
        assert_eq!(dice_artifacts1.dice_chain(), dice_artifacts2.dice_chain());
        Ok(())
    }
}
