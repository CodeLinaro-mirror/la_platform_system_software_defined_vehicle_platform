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

use crate::hwtrust_session::hwtrust_session;
use anyhow::{anyhow, bail};
use diced_open_dice::{
    derive_cdi_private_key_seed, keypair_from_seed, Cdi, DiceContext, KeyAlgorithm, PrivateKeySeed,
};
use hwtrust::{
    dice::Chain,
    publickey::{EcKind, SignatureKind},
};
use openssl::{
    bn::{BigNum, BigNumContext},
    ec::{EcGroup, EcKey, EcPoint},
    nid::Nid,
    pkey::{Id, PKey, Private},
};
use std::ops::DerefMut;

const EC_P256_PRIVATE_KEY_SIZE: usize = 32;
const EC_P256_COORD_SIZE: usize = 32;
const EC_P384_PRIVATE_KEY_SIZE: usize = 48;
const EC_P384_COORD_SIZE: usize = 48;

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

        let cdi_priv_key_seed = derive_cdi_private_key_seed(cdi_attest)?;
        let private_key = match cdi_leaf_claims.subject_public_key().kind() {
            SignatureKind::Ed25519 => {
                // This ends up calling ed25519_set_priv_raw, which expects to receive an Ed25519
                // "seed", which is 32 bytes, instead of the actual Ed25519 private key, which is
                // 64 bytes. It will then do the key derivation itself by calling
                // ED25519_keypair_from_seed and dropping the public key.
                PKey::private_key_from_raw_bytes(cdi_priv_key_seed.as_array(), Id::ED25519)?
            }
            SignatureKind::Ec(EcKind::P256) => ec_private_key_from_seed(
                &cdi_priv_key_seed,
                dice_context_with_subject_key_algirthm(KeyAlgorithm::EcdsaP256),
                Nid::X9_62_PRIME256V1,
                EC_P256_PRIVATE_KEY_SIZE,
                EC_P256_COORD_SIZE,
            )?,
            SignatureKind::Ec(EcKind::P384) => ec_private_key_from_seed(
                &cdi_priv_key_seed,
                dice_context_with_subject_key_algirthm(KeyAlgorithm::EcdsaP384),
                Nid::SECP384R1,
                EC_P384_PRIVATE_KEY_SIZE,
                EC_P384_COORD_SIZE,
            )?,
            _ => bail!("Unsupported key algorithm"),
        };

        Ok(Self { name: cdi_leaf_claims.subject().to_owned(), private_key })
    }
}

fn ec_private_key_from_seed(
    seed: &PrivateKeySeed,
    dice_context: DiceContext,
    curve_id: Nid,
    private_key_size: usize,
    coord_size: usize,
) -> anyhow::Result<PKey<Private>> {
    let (pub_key, pkey) = keypair_from_seed(Some(dice_context), seed.as_array())?;
    let private_number = BigNum::from_slice(&pkey.as_array()[0..private_key_size])?;
    let ec_group = EcGroup::from_curve_name(curve_id)?;
    let mut ctx = BigNumContext::new()?;
    let mut public_key = EcPoint::new(&ec_group)?;
    public_key.set_affine_coordinates_gfp(
        &ec_group,
        BigNum::from_slice(&pub_key[0..coord_size])?.as_ref(),
        BigNum::from_slice(&pub_key[coord_size..])?.as_ref(),
        ctx.deref_mut(),
    )?;
    let ec_key = EcKey::from_private_components(&ec_group, &private_number, &public_key)?;
    Ok(PKey::from_ec_key(ec_key)?)
}

fn dice_context_with_subject_key_algirthm(key_algorithm: KeyAlgorithm) -> DiceContext {
    DiceContext {
        authority_algorithm: key_algorithm, // must be set, but unused in this context
        subject_algorithm: key_algorithm,
    }
}
