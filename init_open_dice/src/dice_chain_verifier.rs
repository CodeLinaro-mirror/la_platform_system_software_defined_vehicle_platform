// Copyright 2024 Google LLC

//! Helper functions for the verifying SDV DICE chain

use anyhow::Result;
use hwtrust::{dice, session::Session};

/// Parses and verifies a CBOR encoded DICE chain according to the Android Profile for DICE
pub fn verify_sdv_dice_chain_cbor(dice_cert_chain: &[u8]) -> Result<()> {
    // session contains the verification options. The current default is to accept from Android14
    // until the latest, Android16 profile version.
    // TODO: b/354861780 - fix the test DICE chain in the test DICE handover so that it confirms
    // to the Android16 profile, and only accept the Android16 profile.
    let session = Session::default();
    let _chain = dice::Chain::from_cbor(&session, dice_cert_chain)?;
    Ok(())
}
