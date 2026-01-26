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

//! This module contains the DiceArtifactsWithDiceChain struct.

use anyhow::{bail, Result};
use diced_open_dice::{BccHandover, Cdi, DiceArtifacts};

/// A wrapper around libdiced_open_dice's BccHandover where the DICE chain is required instead of
/// being optional.
#[derive(Debug)]
pub struct DiceArtifactsWithDiceChain<'a> {
    /// The BccHandover object returned by diced_open_dice::bcc_handover_parse(). It enables
    /// accessing the CDIs and the DICE chains in the DICE handover. Its lifetime is tied to the
    /// lifetime of the buffer that it's parsed from.
    bcc_handover: BccHandover<'a>,
}

impl DiceArtifactsWithDiceChain<'_> {
    /// Constructs a DiceArtifactsWithDiceChain from a libdiced_open_dice BccHandover.
    /// Returns an error if the DICE chain is not present in the BccHandover.
    pub fn from_diced_handover(
        bcc_handover: BccHandover<'_>,
    ) -> Result<DiceArtifactsWithDiceChain<'_>> {
        if bcc_handover.bcc().is_none() {
            bail!("The DICE chain is missing from the DICE handover");
        }
        Ok(DiceArtifactsWithDiceChain { bcc_handover })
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
