// Copyright 2024 Google LLC

//! Constructs a sample SDV DICE handover as a file for testing and validation
//! The code for generating the sample DICE chain in the DICE handover was taken from AVF's
//! diced_sample_inputs::make_sample_bcc_and_cdis(), and was modified
//! 1. to include the SDV specific fields in the last,  Android CDI layer, see
//!    generate_sdv_config_descriptor_cbor() and its usage
//! 2. to have a Security Version field for all CDI layers, because it's required in the SDV
//!    Profile for DICE.

#![cfg(test)]

use anyhow::{anyhow, Context, Result};
use ciborium::{de, ser, value::Value};
use core::ffi::CStr;
use coset::{
    iana, Algorithm, AsCborValue, CborSerializable, CoseKey, KeyOperation, KeyType, Label,
};
use dice_chain_verifier::verify_sdv_dice_chain_cbor;
use diced_open_dice::{
    derive_cdi_private_key_seed, keypair_from_seed, retry_bcc_format_config_descriptor,
    retry_bcc_main_flow, retry_dice_main_flow, Config, DiceArtifacts, DiceConfigValues, DiceMode,
    InputValues, OwnedDiceArtifacts, CDI_SIZE, HASH_SIZE, HIDDEN_SIZE,
};

/// Sample UDS used to perform the root dice flow by `construct_sample_dice_chain_and_cdis()`.
const UDS: &[u8; CDI_SIZE] = &[
    0x65, 0x4f, 0xab, 0xa9, 0xa5, 0xad, 0x0f, 0x5e, 0x15, 0xc3, 0x12, 0xf7, 0x77, 0x45, 0xfa, 0x55,
    0x18, 0x6a, 0xa6, 0x34, 0xb6, 0x7c, 0x82, 0x7b, 0x89, 0x4c, 0xc5, 0x52, 0xd3, 0x27, 0x35, 0x8e,
];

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

fn ed25519_public_key_to_cbor_value(public_key: &[u8]) -> Result<Value> {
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
    .to_cbor_value()
    .context("Failed to serialize CoseKey")
}

fn uds_public_key_cbor_value_from_uds(uds: &[u8; CDI_SIZE]) -> Result<Value> {
    let private_key_seed = derive_cdi_private_key_seed(uds)
        .context("In uds_public_key_cbor_value_from_uds: Failed to derive private key seed.")?;
    let (public_key, _) = keypair_from_seed(private_key_seed.as_array())
        .context("In uds_public_key_cbor_value_from_uds: Failed to generate key pair")?;
    ed25519_public_key_to_cbor_value(&public_key)
}

// SDV Specific values in the Configuration descriptor and the Component Instance Name from the
// Android profile for DICE which is not yet covered by diced_open_dice::DiceConfigValues.
// TODO: b/368535554 - fix this and cover the component_instance_name in
//       diced_open_dice::DiceConfigValues.
struct SdvConfigValues {
    component_instance_name: String,
    verified_boot_enabled: bool,
    build_fingerprint: String,
    system_ext_security_patch: u64,
    product_security_patch: u64,
    vendor_security_patch: u64,
    boot_security_patch: u64,
    sdv_boot_mode_locked: bool,
}

/// Generates Configuration Descriptor that includes the fields from the Android Profile for DICE
/// and the fields specific to SDV's Android layer, and serializes it into CBOR.
fn generate_sdv_config_descriptor_cbor(
    config_values: DiceConfigValues,
    sdv_config_values: SdvConfigValues,
) -> Result<Vec<u8>> {
    // From the Android Profile for DICE
    const COMPONENT_NAME: i64 = -70002;
    const COMPONENT_VERSION: i64 = -70003;
    const RESETTABLE: i64 = -70004;
    const SECURITY_VERSION: i64 = -70005;
    const RKP_VM_MARKER: i64 = -70006;
    const COMPONENT_INSTANCE_NAME: i64 = -70007;

    // From the SDV profile for DICE
    const VERIFIED_BOOT_ENABLED: i64 = -71000;
    const BUILD_FINGERPRINT: i64 = -71001;
    const SYSTEM_EXT_SECURITY_PATCH: i64 = -71002;
    const PRODUCT_SECURITY_PATCH: i64 = -71003;
    const VENDOR_SECURITY_PATCH: i64 = -71004;
    const BOOT_SECURITY_PATCH: i64 = -71005;
    const SDV_BOOT_MODE_LOCKED: i64 = -71006;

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
    config.push((
        Value::Integer(COMPONENT_INSTANCE_NAME.into()),
        Value::Text(sdv_config_values.component_instance_name),
    ));
    config.push((
        Value::Integer(VERIFIED_BOOT_ENABLED.into()),
        Value::Bool(sdv_config_values.verified_boot_enabled),
    ));
    config.push((
        Value::Integer(BUILD_FINGERPRINT.into()),
        Value::Text(sdv_config_values.build_fingerprint),
    ));
    config.push((
        Value::Integer(SYSTEM_EXT_SECURITY_PATCH.into()),
        Value::Integer(sdv_config_values.system_ext_security_patch.into()),
    ));
    config.push((
        Value::Integer(PRODUCT_SECURITY_PATCH.into()),
        Value::Integer(sdv_config_values.product_security_patch.into()),
    ));
    config.push((
        Value::Integer(VENDOR_SECURITY_PATCH.into()),
        Value::Integer(sdv_config_values.vendor_security_patch.into()),
    ));
    config.push((
        Value::Integer(BOOT_SECURITY_PATCH.into()),
        Value::Integer(sdv_config_values.boot_security_patch.into()),
    ));
    config.push((
        Value::Integer(SDV_BOOT_MODE_LOCKED.into()),
        Value::Bool(sdv_config_values.sdv_boot_mode_locked),
    ));
    Ok(Value::Map(config).to_vec()?)
}

/// Constructs a DICE chain from the sample input.
///
/// The DICE chain is of the following structure:
/// public key derived from UDS -> ABL certificate -> AVB certificate -> Android certificate
fn construct_sample_dice_chain_and_cdis() -> Result<OwnedDiceArtifacts> {
    // Gets the root public key in DICE chain (BCC).
    let public_key_value = uds_public_key_cbor_value_from_uds(UDS)?;

    // Gets the ABL certificate to as the root certificate of DICE chain.
    let config_values = DiceConfigValues {
        component_name: Some(CStr::from_bytes_with_nul(b"ABL\0").unwrap()),
        component_version: Some(1),
        resettable: true,
        security_version: Some(1), // Required field in the SDV DICE chain
        ..Default::default()
    };
    let config_descriptor = retry_bcc_format_config_descriptor(&config_values)?;
    let input_values = InputValues::new(
        CODE_HASH_ABL,
        Config::Descriptor(config_descriptor.as_slice()),
        AUTHORITY_HASH_ABL,
        DiceMode::kDiceModeNormal,
        HIDDEN_ABL,
    );
    let (cdi_values, cert) = retry_dice_main_flow(UDS, UDS, &input_values)
        .context("In construct_sample_dice_chain_and_cdis: Failed to run first main flow")?;
    let bcc_value = Value::Array(vec![
        public_key_value,
        de::from_reader(&cert[..]).context("Deserialize root DICE certificate failed")?,
    ]);
    let mut bcc: Vec<u8> = vec![];
    ser::into_writer(&bcc_value, &mut bcc).context("Serialize BCC failed")?;

    // Appends AVB certificate to DICE chain.
    let config_values = DiceConfigValues {
        component_name: Some(CStr::from_bytes_with_nul(b"AVB\0").unwrap()),
        component_version: Some(1),
        resettable: true,
        security_version: Some(1), // Required field in the SDV DICE chain
        ..Default::default()
    };
    let config_descriptor = retry_bcc_format_config_descriptor(&config_values)?;
    let input_values = InputValues::new(
        CODE_HASH_AVB,
        Config::Descriptor(config_descriptor.as_slice()),
        AUTHORITY_HASH_AVB,
        DiceMode::kDiceModeNormal,
        HIDDEN_AVB,
    );
    let dice_artifacts =
        retry_bcc_main_flow(&cdi_values.cdi_attest, &cdi_values.cdi_seal, &bcc, &input_values)
            .context(
                "In construct_sample_dice_chain_and_cdis: Failed to run first bcc main flow",
            )?;

    // Appends Android certificate to DICE chain.
    let config_values = DiceConfigValues {
        component_name: Some(CStr::from_bytes_with_nul(b"Android\0").unwrap()),
        // The OS version from AVB. Same as android.os.Build.VERSION.release
        component_version: Some(15),
        resettable: true,
        // An arbitrary security patch level of the system partition in YYYYMMDD format.
        security_version: Some(20241105),
        rkp_vm_marker: true,
    };
    let sdv_config_values = SdvConfigValues {
        component_instance_name: "SDV instance 1".to_string(),
        verified_boot_enabled: true,
        build_fingerprint: "a build fingerprint".to_string(),
        // An arbitrary security patch level of the system_ext partition in YYYYMMDD format.
        system_ext_security_patch: 20241105,
        // An arbitrary security patch level of the product partition in YYYYMMDD format.
        product_security_patch: 20241105,
        // An arbitrary security patch level of the vendor partition in YYYYMMDD format.
        vendor_security_patch: 20241105,
        // An arbitrary security patch level of the boot partition in YYYYMMDD format.
        boot_security_patch: 20241105,
        sdv_boot_mode_locked: true,
    };
    let config_descriptor = generate_sdv_config_descriptor_cbor(config_values, sdv_config_values)?;
    let input_values = InputValues::new(
        [0u8; HASH_SIZE], // code_hash
        Config::Descriptor(config_descriptor.as_slice()),
        AUTHORITY_HASH_ANDROID,
        DiceMode::kDiceModeNormal,
        [0u8; HIDDEN_SIZE], // hidden
    );
    retry_bcc_main_flow(
        dice_artifacts.cdi_attest(),
        dice_artifacts.cdi_seal(),
        dice_artifacts.bcc().ok_or_else(|| anyhow!("bcc is none"))?,
        &input_values,
    )
    .context("In construct_sample_dice_chain_and_cdis: Failed to run second bcc main flow")
}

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

/// Constructs, serializes into CBOR, and saves a sample SDV DICE handover in a
/// /data/local/tmp/sample_sdv_dice_handover.raw file.
///
/// WARNING: the DICE chain in the constructed handover is not a fully valid SDV DICE chain,
/// because the profileName field of the certificates within the DICE chain is not set to
/// `"android.15"`. To set the profileName, and thus make the test construct a valid SDV DICE
/// chain, modify the `include/dice/config/boringssl_ed25519/dice/config.h` header within the
/// `external/open-dice` library locally, and set the `DICE_PROFILE_NAME` define to `"android.15"`.
#[test]
fn construct_and_save_sample_dice_handover() -> Result<()> {
    // construct the DICE artifacts that comprise the DICE handover.
    let dice_artifacts =
        construct_sample_dice_chain_and_cdis().context("could not construct the DICE artifacts")?;

    // Verify the DICE artifacts
    const FULL_ZERO_CDI: [u8; CDI_SIZE] = [0u8; CDI_SIZE];
    assert!(!dice_artifacts
        .bcc()
        .ok_or_else(|| anyhow!("DICE chain should be present"))?
        .is_empty());
    assert_ne!(dice_artifacts.cdi_attest(), &FULL_ZERO_CDI);
    assert_ne!(dice_artifacts.cdi_seal(), &FULL_ZERO_CDI);

    // Create a ciborium Value::Map from the OwnedDiceArtifacts deserializing the CBOR data in the
    // bcc field
    let dice_artifacts_value = dice_artifacts_to_value(dice_artifacts)?;
    serialize_value_to_file(dice_artifacts_value, "/data/local/tmp/sample_sdv_dice_handover.raw")
}

/// Constructs a sample SDV DICE chain and verifies that it's a valid SDV DICE chain.
/// The test is ignored, because, unless the open-dice library is locally modified, the constructed
/// DICE chain is not a fully valid SDV DICE chain, because the profileName field of the
/// certificates within the DICE chain is not set to `"android.15"`, thus, it fails the
/// verification which makes the test fail.
/// To set the profileName, and thus make the test construct a valid DICE chain and make it pass,
/// modify the `include/dice/config/boringssl_ed25519/dice/config.h` header within the
/// `external/open-dice` library locally, and set the `DICE_PROFILE_NAME` define to `"android.15"`.
///
/// To run this test even if ignored, pass the --include-ignored flag to the test runner:
/// atest sample_dice_handover_test -- --test-arg \
///     com.android.tradefed.testtype.rust.RustBinaryTest:native-test-flag:--include-ignored
#[test]
#[ignore]
fn constructed_sample_dice_chain_is_a_valid_sdv_dice_chain() -> Result<()> {
    let dice_artifacts =
        construct_sample_dice_chain_and_cdis().context("could not construct the DICE artifacts")?;
    verify_sdv_dice_chain_cbor(
        dice_artifacts.bcc().ok_or_else(|| anyhow!("DICE chain should be present"))?,
    )
    .context("DICE chain verification failed")
}
