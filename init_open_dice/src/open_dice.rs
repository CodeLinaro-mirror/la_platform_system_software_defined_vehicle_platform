// Copyright 2024 Google LLC

//! This module mirrors the content in open-dice/include/dice/*.h

use sdv_open_dice_android_bindgen::DiceAndroidHandoverParse;
use sdv_open_dice_cbor_bindgen::{
    DiceDeriveCdiPrivateKeySeed, DiceResult, DICE_CDI_SIZE, DICE_PRIVATE_KEY_SEED_SIZE,
};

use anyhow::{anyhow, bail, Result};
use std::ptr;

/// The size of a CDI.
pub const CDI_SIZE: usize = DICE_CDI_SIZE as usize;
/// The size of a CDI private key
pub const PRIVATE_KEY_SEED_SIZE: usize = DICE_PRIVATE_KEY_SEED_SIZE as usize;
/// Array type of CDIs.
pub type Cdi = [u8; CDI_SIZE];
/// Array type of a private key derived from a CDI_Attest
pub type CdiPrivateKeySeed = [u8; PRIVATE_KEY_SEED_SIZE];

/// A trait for types that represent Dice artifacts, which include:
///
/// - Attestation CDI
/// - Sealing CDI
/// - Boot Certificate Chain
///
/// Types that implement this trait provide an access these artifacts.
pub trait DiceArtifacts {
    /// Returns a reference to the attestation CDI.
    fn cdi_attest(&self) -> &Cdi;

    /// Returns a reference to the sealing CDI.
    fn cdi_seal(&self) -> &Cdi;

    /// Returns a reference to the Boot Certificate Chain, if present.
    fn dice_chain(&self) -> &[u8];
}

/// An Android DICE handover object combines the DICE chain and CDIs in a single CBOR object.
/// This struct is used as return of the function `android_dice_handover_parse`, its lifetime is
/// tied to the lifetime of the raw handover slice.
#[derive(Debug)]
pub struct SdvDiceHandover<'a> {
    /// Attestation CDI.
    cdi_attest: &'a Cdi,
    /// Sealing CDI.
    cdi_seal: &'a Cdi,
    /// DICE chain.
    dice_chain: &'a [u8],
}

impl<'a> DiceArtifacts for SdvDiceHandover<'a> {
    fn cdi_attest(&self) -> &Cdi {
        self.cdi_attest
    }

    fn cdi_seal(&self) -> &Cdi {
        self.cdi_seal
    }

    fn dice_chain(&self) -> &[u8] {
        self.dice_chain
    }
}

/// This function parses the `handover` to extracts the DICE chain and CDIs.
/// The lifetime of the returned `DiceAndroidHandover` is tied to the given `handover` slice.
pub fn dice_handover_parse(handover: &[u8]) -> Result<SdvDiceHandover> {
    let mut cdi_attest: *const u8 = ptr::null();
    let mut cdi_seal: *const u8 = ptr::null();
    let mut chain: *const u8 = ptr::null();
    let mut chain_size = 0;
    check_result(
        // SAFETY: The `handover` is only read and never stored and the returned pointers should
        // all point within the address range of the `handover` or be NULL.
        unsafe {
            DiceAndroidHandoverParse(
                handover.as_ptr(),
                handover.len(),
                &mut cdi_attest,
                &mut cdi_seal,
                &mut chain,
                &mut chain_size,
            )
        },
        chain_size,
    )?;
    let cdi_attest = sub_slice(handover, cdi_attest, CDI_SIZE)?;
    let cdi_seal = sub_slice(handover, cdi_seal, CDI_SIZE)?;
    let dice_chain = sub_slice(handover, chain, chain_size)?;
    Ok(SdvDiceHandover {
        cdi_attest: cdi_attest.try_into()?,
        cdi_seal: cdi_seal.try_into()?,
        dice_chain,
    })
}

/// Derives a private key from a CDI_Attest value.
/// More specifically, it does KDF(32, cdi_attest, ASYM_SALT, "Key Pair").
pub fn derive_cdi_private_key_seed(cdi_attest: &Cdi) -> Result<CdiPrivateKeySeed> {
    let mut cdi_private_key_seed: CdiPrivateKeySeed = [0; PRIVATE_KEY_SEED_SIZE];

    check_result(
        // SAFETY: The pointers passed are only used locally by the C function and not
        // kept by the C-code. The pointers refer to fixed sized-arrays.
        // No memory is allocated or freed by this C call.
        unsafe {
            DiceDeriveCdiPrivateKeySeed(
                ptr::null_mut(), /* context, not used */
                cdi_attest.as_ptr(),
                cdi_private_key_seed.as_mut_ptr(),
            )
        },
        0, /* buffer_required_size. Not applicable for DiceDeriveCdiPrivateKeySeed */
    )?;

    Ok(cdi_private_key_seed)
}

/// Gets a slice the `addr` points to and of length `len`.
/// The slice should be contained in the buffer.
fn sub_slice(buffer: &[u8], addr: *const u8, len: usize) -> Result<&[u8]> {
    if addr.is_null() || !buffer.as_ptr_range().contains(&addr) {
        bail!(anyhow!("Platform error"));
    }
    // SAFETY: This is safe because addr is not null and is within the range of the buffer.
    let start: usize = unsafe { addr.offset_from(buffer.as_ptr()).try_into()? };
    start
        .checked_add(len)
        .and_then(|end| buffer.get(start..end))
        .ok_or(anyhow::Error::msg("Platform error"))
}

/// Checks the given `DiceResult`. Returns an error if it's not OK.
pub fn check_result(result: DiceResult, buffer_required_size: usize) -> Result<()> {
    match result {
        DiceResult::kDiceResultOk => Ok(()),
        DiceResult::kDiceResultInvalidInput => Err(anyhow::Error::msg("Invalid input")),
        DiceResult::kDiceResultBufferTooSmall => {
            Err(anyhow::Error::msg(format!("Buffer too small {}", buffer_required_size)))
        }
        DiceResult::kDiceResultPlatformError => Err(anyhow::Error::msg("Platform error")),
    }
}

#[test]
fn derive_cdi_private_key_seed_ok() -> Result<()> {
    let cdi_attest = [42; CDI_SIZE];
    let _cdi_private_key_seed = derive_cdi_private_key_seed(&cdi_attest)?;
    Ok(())
}
