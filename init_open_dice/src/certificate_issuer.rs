// Copyright 2025 Google LLC

use crate::hwtrust_session::hwtrust_session;
use anyhow::{anyhow, bail};
use diced_open_dice::{derive_cdi_private_key_seed, Cdi};
use hwtrust::{dice::Chain, publickey::SignatureKind};
use openssl::pkey::{Id, PKey, Private};

/// Information on CDI Leaf useful for creating a Signer Certificate.
pub struct CertificateIssuer {
    /// Issuer name
    pub name: String,
    /// Issuer Private key
    pub private_key: PKey<Private>,
}

impl CertificateIssuer {
    /// Derives CertificateIssuer from the given DICE artifacts
    pub fn from_dice_artifacts(
        cdi_attest: &Cdi,
        android_dice_chain: &[u8],
    ) -> anyhow::Result<Self> {
        // TODO: b/392544520 - Consider doing a full SDV DICE chain verification here.
        let android_dice_chain = Chain::from_cbor(&hwtrust_session(), android_dice_chain)?;

        let cdi_leaf_claims =
            android_dice_chain.payloads().last().ok_or(anyhow!("Android DICE chain is empty"))?;

        // TODO: b/391534773 - If we decide on supporting other types, derive accordingly.
        // libdiced_open_dice, which we use, assumes Ed25519.

        if cdi_leaf_claims.subject_public_key().kind() != SignatureKind::Ed25519 {
            bail!(
                "Unsupported key type for the Android SDV CDI: {:?}",
                cdi_leaf_claims.subject_public_key().kind()
            );
        }

        let private_key_seed = derive_cdi_private_key_seed(cdi_attest)?;

        // This ends up calling ed25519_set_priv_raw, which expects to receive an Ed25519 "seed",
        // which is 32 bytes, instead of the actual Ed25519 private key, which is 64 bytes.  It
        // will then do the key derivation itself by calling ED25519_keypair_from_seed and dropping
        // the public key.
        let private_key =
            PKey::private_key_from_raw_bytes(private_key_seed.as_array(), Id::ED25519)?;

        Ok(Self { name: cdi_leaf_claims.subject().to_owned(), private_key })
    }
}
