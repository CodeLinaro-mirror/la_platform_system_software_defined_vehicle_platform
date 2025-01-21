// Copyright 2025 Google LLC

//! This module contains the SdvDiceArtifacts struct.

use anyhow::{bail, Result};
use diced_open_dice::{BccHandover, Cdi, DiceArtifacts};

/// SDV's wrapper around libdiced_open_dice's BccHandover. This wrapper is only required, because
/// the DICE chain in the BccHandover is optional, while in the SDV DICE handover it's required.
#[derive(Debug)]
pub struct SdvDiceArtifacts<'a> {
    /// The BccHandover object returned by diced_open_dice::bcc_handover_parse(). It enables
    /// accessing the CDIs and the DICE chains in the DICE handover. Its lifetime is tied to the
    /// lifetime of the buffer that it's parsed from.
    bcc_handover: BccHandover<'a>,
}

impl SdvDiceArtifacts<'_> {
    /// Constructs a SdvDiceArtifacts from a libdiced_open_dice BccHandover.
    /// Returns an error if the DICE chain is not present in the BccHandover.
    pub fn from_diced_handover(bcc_handover: BccHandover<'_>) -> Result<SdvDiceArtifacts<'_>> {
        if bcc_handover.bcc().is_none() {
            bail!("The DICE chain is missing from the DICE handover");
        }
        Ok(SdvDiceArtifacts { bcc_handover })
    }

    /// Returns a reference to the attestation CDI.
    pub fn cdi_attest(&self) -> &Cdi {
        self.bcc_handover.cdi_attest()
    }

    /// Returns a reference to the sealing CDI.
    pub fn cdi_seal(&self) -> &Cdi {
        self.bcc_handover.cdi_seal()
    }

    /// Returns a reference to the DICE chain.
    pub fn dice_chain(&self) -> &[u8] {
        self.bcc_handover.bcc().expect("verified when creating the object")
    }
}
