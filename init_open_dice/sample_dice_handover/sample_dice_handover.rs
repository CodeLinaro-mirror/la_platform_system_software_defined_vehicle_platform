// Copyright 2024 Google LLC

//! Create a sample SDV DICE handover as a file for testing and validation

#![cfg(test)]

use anyhow::Result;
use ciborium::value::Value;
use coset::CborSerializable;
use dice_chain_verifier::verify_sdv_dice_chain_cbor;
use diced_open_dice::{DiceArtifacts, OwnedDiceArtifacts, CDI_SIZE};
use diced_sample_inputs::make_sample_bcc_and_cdis;

/// Converts the OwnedDiceArtifacts into the ciborium Value representation
fn dice_artifacts_to_value(dice_artifacts: OwnedDiceArtifacts) -> Result<Value> {
    const CDI_ATTEST_KEY: i64 = 1;
    const CDI_SEAL_KEY: i64 = 2;
    const DICE_CHAIN_KEY: i64 = 3;
    Ok(Value::Map(vec![
        (Value::Integer(CDI_ATTEST_KEY.into()), Value::Bytes(dice_artifacts.cdi_attest().to_vec())),
        (Value::Integer(CDI_SEAL_KEY.into()), Value::Bytes(dice_artifacts.cdi_seal().to_vec())),
        // The DICE chain is stored as a serialized CBOR in the bcc field, it must be deserialized
        // first so then the complete handover including the CDI values can be serialized together
        // into CBOR.
        (
            Value::Integer(DICE_CHAIN_KEY.into()),
            Value::from_slice(dice_artifacts.bcc().expect("DICE chain should be present"))?,
        ),
    ]))
}

fn serialize_value_to_file(value: Value, path: &str) -> Result<()> {
    // 1) serialize to ciborium map into CBOR
    // 2) write CBOR data into file
    std::fs::write(path, value.to_vec()?.as_slice())?;
    Ok(())
}

/// Creates, verifies, and serializes a sampile SDV DICE handover as CBOR into
/// /data/local/tmp/sample_sdv_dice_handover.raw
#[test]
fn create_sample_dice_handover_test() -> Result<()> {
    // Create the DICE artifacts that comprise the DICE handover.
    let dice_artifacts = make_sample_bcc_and_cdis()?;

    // Verify the DICE artifacts
    const FULL_ZERO_CDI: [u8; CDI_SIZE] = [0u8; CDI_SIZE];
    verify_sdv_dice_chain_cbor(dice_artifacts.bcc().expect("DICE chain should be present"))?;
    assert_ne!(dice_artifacts.cdi_attest(), &FULL_ZERO_CDI);
    assert_ne!(dice_artifacts.cdi_seal(), &FULL_ZERO_CDI);

    // Create a ciborium Value::Map from the OwnedDiceArtifacts deserializing the CBOR data in the
    // bcc field
    let dice_artifacts_value = dice_artifacts_to_value(dice_artifacts)?;
    serialize_value_to_file(dice_artifacts_value, "/data/local/tmp/sample_sdv_dice_handover.raw")
}
