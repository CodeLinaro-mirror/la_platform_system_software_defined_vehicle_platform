// Copyright 2021, The Android Open Source Project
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

//! This module provides a set of sample input values for a DICE chain, a sample UDS,
//! as well as tuple of CDIs and BCC derived thereof.

// TODO: b/399341638 - upstream and remove this fork.

use anyhow::{anyhow, Context, Result};
use ciborium::{de, ser, value::Value};
use coset::{
    iana, Algorithm, AsCborValue, CborSerializable, CoseKey, KeyOperation, KeyType, Label,
};
use diced_open_dice::{
    bcc_handover_main_flow, bcc_handover_parse, derive_cdi_private_key_seed, keypair_from_seed,
    retry_dice_main_flow, Cdi, Config, DiceArtifacts, DiceConfigValues, DiceContext, DiceMode,
    InputValues, KeyAlgorithm, OwnedDiceArtifacts, HASH_SIZE, HIDDEN_SIZE,
};

/// The following values are Input values for the DICE chain for all layers in the sample DICE
/// chain. See https://pigweed.googlesource.com/open-dice/+/HEAD/docs/specification.md#input-values
///
/// The DICE chain is of the following structure:
/// public key derived from UDS -> ABL certificate -> AVB certificate -> Android certificate

/// The Code Input value of the ABL CDI layer
const CODE_HASH_ABL: [u8; HASH_SIZE] = [
    0x16, 0x48, 0xf2, 0x55, 0x53, 0x23, 0xdd, 0x15, 0x2e, 0x83, 0x38, 0xc3, 0x64, 0x38, 0x63, 0x26,
    0x0f, 0xcf, 0x5b, 0xd1, 0x3a, 0xd3, 0x40, 0x3e, 0x23, 0xf8, 0x34, 0x4c, 0x6d, 0xa2, 0xbe, 0x25,
    0x1c, 0xb0, 0x29, 0xe8, 0xc3, 0xfb, 0xb8, 0x80, 0xdc, 0xb1, 0xd2, 0xb3, 0x91, 0x4d, 0xd3, 0xfb,
    0x01, 0x0f, 0xe4, 0xe9, 0x46, 0xa2, 0xc0, 0x26, 0x57, 0x5a, 0xba, 0x30, 0xf7, 0x15, 0x98, 0x14,
];
/// The Authority Data Input value of the ABL CDI layer
const AUTHORITY_HASH_ABL: [u8; HASH_SIZE] = [
    0xf9, 0x00, 0x9d, 0xc2, 0x59, 0x09, 0xe0, 0xb6, 0x98, 0xbd, 0xe3, 0x97, 0x4a, 0xcb, 0x3c, 0xe7,
    0x6b, 0x24, 0xc3, 0xe4, 0x98, 0xdd, 0xa9, 0x6a, 0x41, 0x59, 0x15, 0xb1, 0x23, 0xe6, 0xc8, 0xdf,
    0xfb, 0x52, 0xb4, 0x52, 0xc1, 0xb9, 0x61, 0xdd, 0xbc, 0x5b, 0x37, 0x0e, 0x12, 0x12, 0xb2, 0xfd,
    0xc1, 0x09, 0xb0, 0xcf, 0x33, 0x81, 0x4c, 0xc6, 0x29, 0x1b, 0x99, 0xea, 0xae, 0xfd, 0xaa, 0x0d,
];
/// The Hidden Inputs Input value of the ABL CDI layer
const HIDDEN_ABL: [u8; HIDDEN_SIZE] = [
    0xa2, 0x01, 0xd0, 0xc0, 0xaa, 0x75, 0x3c, 0x06, 0x43, 0x98, 0x6c, 0xc3, 0x5a, 0xb5, 0x5f, 0x1f,
    0x0f, 0x92, 0x44, 0x3b, 0x0e, 0xd4, 0x29, 0x75, 0xe3, 0xdb, 0x36, 0xda, 0xc8, 0x07, 0x97, 0x4d,
    0xff, 0xbc, 0x6a, 0xa4, 0x8a, 0xef, 0xc4, 0x7f, 0xf8, 0x61, 0x7d, 0x51, 0x4d, 0x2f, 0xdf, 0x7e,
    0x8c, 0x3d, 0xa3, 0xfc, 0x63, 0xd4, 0xd4, 0x74, 0x8a, 0xc4, 0x14, 0x45, 0x83, 0x6b, 0x12, 0x7e,
];
/// The Code Input value of the AVB CDI layer
const CODE_HASH_AVB: [u8; HASH_SIZE] = [
    0xa4, 0x0c, 0xcb, 0xc1, 0xbf, 0xfa, 0xcc, 0xfd, 0xeb, 0xf4, 0xfc, 0x43, 0x83, 0x7f, 0x46, 0x8d,
    0xd8, 0xd8, 0x14, 0xc1, 0x96, 0x14, 0x1f, 0x6e, 0xb3, 0xa0, 0xd9, 0x56, 0xb3, 0xbf, 0x2f, 0xfa,
    0x88, 0x70, 0x11, 0x07, 0x39, 0xa4, 0xd2, 0xa9, 0x6b, 0x18, 0x28, 0xe8, 0x29, 0x20, 0x49, 0x0f,
    0xbb, 0x8d, 0x08, 0x8c, 0xc6, 0x54, 0xe9, 0x71, 0xd2, 0x7e, 0xa4, 0xfe, 0x58, 0x7f, 0xd3, 0xc7,
];
/// The Authority Data Input value of the AVB CDI layer
const AUTHORITY_HASH_AVB: [u8; HASH_SIZE] = [
    0xb2, 0x69, 0x05, 0x48, 0x56, 0xb5, 0xfa, 0x55, 0x6f, 0xac, 0x56, 0xd9, 0x02, 0x35, 0x2b, 0xaa,
    0x4c, 0xba, 0x28, 0xdd, 0x82, 0x3a, 0x86, 0xf5, 0xd4, 0xc2, 0xf1, 0xf9, 0x35, 0x7d, 0xe4, 0x43,
    0x13, 0xbf, 0xfe, 0xd3, 0x36, 0xd8, 0x1c, 0x12, 0x78, 0x5c, 0x9c, 0x3e, 0xf6, 0x66, 0xef, 0xab,
    0x3d, 0x0f, 0x89, 0xa4, 0x6f, 0xc9, 0x72, 0xee, 0x73, 0x43, 0x02, 0x8a, 0xef, 0xbc, 0x05, 0x98,
];
/// The Hidden Inputs Input value of the AVB CDI layer
const HIDDEN_AVB: [u8; HIDDEN_SIZE] = [
    0x5b, 0x3f, 0xc9, 0x6b, 0xe3, 0x95, 0x59, 0x40, 0x5e, 0x64, 0xe5, 0x64, 0x3f, 0xfd, 0x21, 0x09,
    0x9d, 0xf3, 0xcd, 0xc7, 0xa4, 0x2a, 0xe2, 0x97, 0xdd, 0xe2, 0x4f, 0xb0, 0x7d, 0x7e, 0xf5, 0x8e,
    0xd6, 0x4d, 0x84, 0x25, 0x54, 0x41, 0x3f, 0x8f, 0x78, 0x64, 0x1a, 0x51, 0x27, 0x9d, 0x55, 0x8a,
    0xe9, 0x90, 0x35, 0xab, 0x39, 0x80, 0x4b, 0x94, 0x40, 0x84, 0xa2, 0xfd, 0x73, 0xeb, 0x35, 0x7a,
];
/// The Authority Data Input value of the Android CDI layer
const AUTHORITY_HASH_ANDROID: [u8; HASH_SIZE] = [
    0x04, 0x25, 0x5d, 0x60, 0x5f, 0x5c, 0x45, 0x0d, 0xf2, 0x9a, 0x6e, 0x99, 0x30, 0x03, 0xb8, 0xd6,
    0xe1, 0x99, 0x71, 0x1b, 0xf8, 0x44, 0xfa, 0xb5, 0x31, 0x79, 0x1c, 0x37, 0x68, 0x4e, 0x1d, 0xc0,
    0x24, 0x74, 0x68, 0xf8, 0x80, 0x20, 0x3e, 0x44, 0xb1, 0x43, 0xd2, 0x9c, 0xfc, 0x12, 0x9e, 0x77,
    0x0a, 0xde, 0x29, 0x24, 0xff, 0x2e, 0xfa, 0xc7, 0x10, 0xd5, 0x73, 0xd4, 0xc6, 0xdf, 0x62, 0x9f,
];

fn ed25519_public_key_to_cose_key(public_key: &[u8]) -> CoseKey {
    CoseKey {
        kty: KeyType::Assigned(iana::KeyType::OKP),
        alg: Some(Algorithm::Assigned(iana::Algorithm::EdDSA)),
        key_ops: vec![KeyOperation::Assigned(iana::KeyOperation::Verify)].into_iter().collect(),
        params: vec![
            (
                Label::Int(iana::Ec2KeyParameter::Crv as i64),
                Value::from(iana::EllipticCurve::Ed25519 as u64),
            ),
            (Label::Int(iana::Ec2KeyParameter::X as i64), Value::Bytes(public_key.to_vec())),
        ],
        ..Default::default()
    }
}

/// Derives the public key of a given Unique Device Secret (UDS)
/// It assumes ED25519.
pub fn uds_public_key_from_uds(uds: &Cdi) -> Result<CoseKey> {
    let private_key_seed = derive_cdi_private_key_seed(uds)
        .context("In uds_public_key_from_uds: Failed to derive private key seed.")?;
    let (public_key, _) = keypair_from_seed(None, private_key_seed.as_array())
        .context("In uds_public_key_from_uds: Failed to generate key pair")?;
    Ok(ed25519_public_key_to_cose_key(&public_key))
}

/// Builder for DiceArtifacts
pub struct TestDiceArtifactsBuilder {
    /// The Unique Device Secret (UDS).
    pub uds: Cdi,
    /// Additional configuration values to be added to the Android CDI.
    pub additional_leaf_cdi_config_values: Vec<(Value, Value)>,
    /// The Component Instance Name to be set on the Android CDI.
    pub component_instance_name: String,
    /// Key algorithm used for Dice.
    pub key_algorithm: KeyAlgorithm,
}

impl TestDiceArtifactsBuilder {
    /// Constructs DICE artifacts from the sample input.
    ///
    /// The DICE chain is of the following structure:
    /// public key derived from UDS -> ABL certificate -> AVB certificate -> Android certificate
    pub fn build(self) -> Result<OwnedDiceArtifacts> {
        // Gets the root public key in DICE chain (BCC).
        let public_key_value = uds_public_key_from_uds(&self.uds)?
            .to_cbor_value()
            .context("Failed to serialize CoseKey")?;

        // Gets the ABL certificate to as the root certificate of DICE chain.
        let config_values = DiceConfigValues {
            component_name: Some(c"ABL"),
            component_version: Some(1),
            resettable: true,
            security_version: Some(2),
            ..Default::default()
        };
        let config_descriptor = generate_config_descriptor_cbor(config_values, &[], None)?;
        let input_values = InputValues::new(
            CODE_HASH_ABL,
            Config::Descriptor(config_descriptor.as_slice()),
            AUTHORITY_HASH_ABL,
            DiceMode::kDiceModeNormal,
            HIDDEN_ABL,
        );
        let (cdi_values, cert) = retry_dice_main_flow(&self.uds, &self.uds, &input_values)
            .context("DiceArtifactsBuilder: Failed to run first main flow")?;
        let bcc_value = Value::Array(vec![
            public_key_value,
            de::from_reader(&cert[..]).context("Deserialize root DICE certificate failed")?,
        ]);
        let mut bcc: Vec<u8> = vec![];
        ser::into_writer(&bcc_value, &mut bcc).context("Serialize BCC failed")?;

        // Appends AVB certificate to DICE chain.
        let config_values = DiceConfigValues {
            component_name: Some(c"AVB"),
            component_version: Some(1),
            resettable: true,
            security_version: Some(2),
            ..Default::default()
        };
        let config_descriptor = generate_config_descriptor_cbor(config_values, &[], None)?;
        let input_values = InputValues::new(
            CODE_HASH_AVB,
            Config::Descriptor(config_descriptor.as_slice()),
            AUTHORITY_HASH_AVB,
            DiceMode::kDiceModeNormal,
            HIDDEN_AVB,
        );
        let dice_artifacts = extend_dice_chain(
            &cdi_values.cdi_attest,
            &cdi_values.cdi_seal,
            &bcc,
            &input_values,
            KeyAlgorithm::Ed25519,
            self.key_algorithm,
        )
        .context("DiceArtifactsBuilder: Failed to run first bcc main flow")?;

        // Appends Android certificate to DICE chain.
        let config_values = DiceConfigValues {
            component_name: Some(c"Android"),
            // The OS version from AVB. Same as android.os.Build.VERSION.release
            component_version: Some(15),
            resettable: true,
            // An arbitrary security patch level of the system partition in YYYYMMDD format.
            security_version: Some(20241105),
            rkp_vm_marker: true,
        };
        let config_descriptor = generate_config_descriptor_cbor(
            config_values,
            &self.additional_leaf_cdi_config_values,
            Some(self.component_instance_name),
        )?;
        let input_values = InputValues::new(
            [0u8; HASH_SIZE], // code_hash
            Config::Descriptor(config_descriptor.as_slice()),
            AUTHORITY_HASH_ANDROID,
            DiceMode::kDiceModeNormal,
            [0u8; HIDDEN_SIZE], // hidden
        );
        extend_dice_chain(
            dice_artifacts.cdi_attest(),
            dice_artifacts.cdi_seal(),
            dice_artifacts.bcc().ok_or_else(|| anyhow!("bcc is none"))?,
            &input_values,
            self.key_algorithm,
            self.key_algorithm,
        )
        .context("DiceArtifactsBuilder: Failed to run second bcc main flow")
    }
}

fn extend_dice_chain(
    cdi_attest: &Cdi,
    cdi_seal: &Cdi,
    bcc: &[u8],
    input_values: &InputValues,
    authority_algorithm: KeyAlgorithm,
    subject_algorithm: KeyAlgorithm,
) -> anyhow::Result<OwnedDiceArtifacts> {
    let current_handover = Value::Map(vec![
        (Value::Integer(1.into()), Value::Bytes(cdi_attest.to_vec())),
        (Value::Integer(2.into()), Value::Bytes(cdi_seal.to_vec())),
        (Value::Integer(3.into()), Value::from_slice(bcc)?),
    ])
    .to_vec()?;
    let mut buffer = [0; 4096];
    let next_handover_size = bcc_handover_main_flow(
        &current_handover,
        input_values,
        &mut buffer,
        DiceContext { authority_algorithm, subject_algorithm },
    )?;
    Ok(bcc_handover_parse(&buffer[0..next_handover_size])?.try_into()?)
}

/// Generates Configuration Descriptor that includes the fields from the Android Profile for DICE
/// and any additional config values, and serializes it into CBOR.
fn generate_config_descriptor_cbor(
    config_values: DiceConfigValues,
    additional_config_values: &[(Value, Value)],
    vm_instance_name: Option<String>,
) -> Result<Vec<u8>> {
    // From the Android Profile for DICE
    const COMPONENT_NAME: i64 = -70002;
    const COMPONENT_VERSION: i64 = -70003;
    const RESETTABLE: i64 = -70004;
    const SECURITY_VERSION: i64 = -70005;
    const RKP_VM_MARKER: i64 = -70006;
    const COMPONENT_INSTANCE_NAME: i64 = -70007;

    // Adding the map entries in the order specified by the Deterministically Encoded CBOR, see
    // https://www.rfc-editor.org/rfc/rfc8949.html#name-core-deterministic-encoding

    let mut config = vec![];
    if let Some(component_name) = config_values.component_name {
        config.push((
            Value::Integer(COMPONENT_NAME.into()),
            Value::Text(component_name.to_str()?.to_string()),
        ))
    }
    if let Some(component_version) = config_values.component_version {
        config.push((
            Value::Integer(COMPONENT_VERSION.into()),
            Value::Integer(component_version.into()),
        ))
    }
    if config_values.resettable {
        config.push((Value::Integer(RESETTABLE.into()), Value::Null))
    }
    if let Some(security_version) = config_values.security_version {
        config.push((
            Value::Integer(SECURITY_VERSION.into()),
            Value::Integer(security_version.into()),
        ))
    }
    if config_values.rkp_vm_marker {
        config.push((Value::Integer(RKP_VM_MARKER.into()), Value::Null))
    }

    // TODO: b/399341638 - cover the component_instance_name in diced_open_dice::DiceConfigValues.
    if let Some(vm_instance_name) = vm_instance_name {
        config
            .push((Value::Integer(COMPONENT_INSTANCE_NAME.into()), Value::Text(vm_instance_name)));
    }

    // TODO: b/399341638 - add the additional_config_values in the order specified by the
    //       Deterministically Encoded CBOR
    // TODO: b/399341638 - make sure that the additional_config_values do not collide with the
    //       common ones.
    config.append(&mut additional_config_values.to_owned());

    Ok(Value::Map(config).to_vec()?)
}
