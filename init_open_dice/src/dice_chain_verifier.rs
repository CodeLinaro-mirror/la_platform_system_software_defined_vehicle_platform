// Copyright 2024 Google LLC

//! Helper functions for the verifying SDV DICE chain

use anyhow::{anyhow, bail, Context, Result};
use ciborium::{de::from_reader, value::Value};
use hwtrust::dice;
use std::io::Read;

mod hwtrust_session;
use hwtrust_session::hwtrust_session;

// TODO: b/385343554 - Move this to a common place so to remove duplication with
// sample_dice_handover and also have it available to shared code that will be used in
// sdv_sd_agent's CredentialsChecker
const VERIFIED_BOOT_STATE: i64 = -71000;
const BUILD_FINGERPRINT: i64 = -71001;
const SYSTEM_EXT_SECURITY_PATCH: i64 = -71002;
const PRODUCT_SECURITY_PATCH: i64 = -71003;
const VENDOR_SECURITY_PATCH: i64 = -71004;
const BOOT_SECURITY_PATCH: i64 = -71005;
const SDV_BOOT_MODE: i64 = -71006;

/// Parses and verifies a CBOR encoded DICE chain according to the Android Profile for DICE
pub fn verify_sdv_dice_chain_cbor(dice_cert_chain: &[u8]) -> Result<()> {
    // Chain::from_cbor() verifies, not just parses the DICE chain, and Session contains the
    // options for the verification.
    let chain = dice::Chain::from_cbor(&hwtrust_session(), dice_cert_chain)?;
    // Verifying that the security version field of the configuration descriptor is present in all
    // layers.
    // Note that the android.16 profile version already makes the security version required, and
    // Chain::from_cbor() would verify its presence if Android15 was not allowed in the Options,
    // which would make this check redundant. However, the android.16 profile version is still WIP.
    for payload in chain.payloads().iter() {
        payload
            .config_desc()
            .security_version()
            .ok_or_else(|| anyhow!("Security Version is required on all layers"))?;
    }

    let mut first_vm_specific_payload: Option<&dice::Payload> = None;
    // Getting the first layer that has the RKP VM Marker set, and there can only be one
    for payload_with_rkp_vm_marker in
        chain.payloads().iter().filter(|payload| payload.config_desc().rkp_vm_marker())
    {
        if first_vm_specific_payload.is_none() {
            first_vm_specific_payload = Some(payload_with_rkp_vm_marker);
        } else {
            bail!("RKP VM Marker is required on the first VM specific layer of the Android DICE chain, and must not present on any other layer");
        }
    }

    let first_vm_specific_configuration_descriptor = first_vm_specific_payload
        .ok_or_else(|| anyhow!("RKP VM Marker is required on the first VM specific layer of the Android DICE chain"))?
        .config_desc();

    if first_vm_specific_configuration_descriptor
        .component_instance_name()
        .filter(|s| !s.is_empty())
        .is_none()
    {
        bail!("Component Instance Name is required on the first VM specific layer of the Android DICE Chain");
    }

    // The Android CDI's configuration descriptor is the last in the payloads array.
    let android_cdi_configuration_descriptor =
        chain.payloads().last().ok_or_else(|| anyhow!("DICE chain is required"))?.config_desc();

    validate_android_cdi_component_version(android_cdi_configuration_descriptor)?;
    validate_android_cdi_security_version(android_cdi_configuration_descriptor)?;
    validate_android_cdi_verified_boot_state(android_cdi_configuration_descriptor)?;
    validate_android_cdi_build_fingerprint(android_cdi_configuration_descriptor)?;
    validate_android_cdi_system_ext_security_patch(android_cdi_configuration_descriptor)?;
    validate_android_cdi_product_security_patch(android_cdi_configuration_descriptor)?;
    validate_android_cdi_vendor_security_patch(android_cdi_configuration_descriptor)?;
    validate_android_cdi_boot_security_patch(android_cdi_configuration_descriptor)?;
    validate_android_cdi_sdv_boot_mode(android_cdi_configuration_descriptor)?;
    Ok(())
}

/// Returns whether Component Version in the Android CDI is valid
fn validate_android_cdi_component_version(config_desc: &dice::ConfigDesc) -> Result<()> {
    // TODO: b/368535554 - Ideally, this function should validate that the Component Version
    // matches the OS version, i.e. the ro.build.version.release, but that would make development
    // and testing difficult. Thus, it validates that the Component Version is an integer and has a
    // reasonable OS version value.
    const MINIMUM_OS_VERSION: i64 = 15;
    let component_version = config_desc
        .component_version()
        .ok_or_else(|| anyhow!("Android CDI: Component Version is required"))?;
    match component_version {
        dice::ComponentVersion::Integer(n) => {
            if *n < MINIMUM_OS_VERSION {
                bail!("Android CDI: Invalid Component Version value")
            }
        }
        dice::ComponentVersion::String(_) => {
            bail!("Android CDI: Component Version must be an int")
        }
    };
    Ok(())
}

/// Returns whether Security Version in the Android CDI is valid
fn validate_android_cdi_security_version(config_desc: &dice::ConfigDesc) -> Result<()> {
    // TODO: b/368535554 - Ideally, this function should validate that the Security Version
    // matches the security patch level of the system partition, i.e.
    // ro.build.version.security_patch, but that would make development and testing difficult.
    // Thus, it validates that the Security Version has a reasonable value.
    let security_version = config_desc
        .security_version()
        .ok_or_else(|| anyhow!("Android CDI: Security Version is required"))?;
    // The day value is not validated, because that does not necessarily correspond to a real date
    // in the system security patch level
    validate_security_patch_level_format_without_the_day_value(security_version)
        .context("Android CDI: Invalid Security Version")
}

/// Returns whether Verified Boot State in the Android CDI is valid
fn validate_android_cdi_verified_boot_state(config_desc: &dice::ConfigDesc) -> Result<()> {
    let verified_boot_state =
        get_text_extension_value(config_desc.extensions(), VERIFIED_BOOT_STATE)
            .context("Verified Boot State")?;
    if !["green", "yellow", "orange"].contains(&verified_boot_state.as_str()) {
        bail!("Invalid Verified Boot State value: {verified_boot_state}")
    }
    Ok(())
}

/// Returns whether Build Fingerprint in the Android CDI is valid
fn validate_android_cdi_build_fingerprint(config_desc: &dice::ConfigDesc) -> Result<()> {
    // TODO: b/368535554 - Do stricter validation on the build fingerprint
    let _build_fingerprint = get_text_extension_value(config_desc.extensions(), BUILD_FINGERPRINT)
        .context("Build Fingerprint")?;
    Ok(())
}

/// Returns whether the system_ext Security Patch Level in the Android CDI is valid
fn validate_android_cdi_system_ext_security_patch(config_desc: &dice::ConfigDesc) -> Result<()> {
    validate_security_patch_level_format(get_integer_extension_value(
        config_desc.extensions(),
        SYSTEM_EXT_SECURITY_PATCH,
    )?)
    .context("Android CDI: system_ext Security Patch Level")
}

/// Returns whether the product Security Patch Level in the Android CDI is valid
fn validate_android_cdi_product_security_patch(config_desc: &dice::ConfigDesc) -> Result<()> {
    validate_security_patch_level_format(get_integer_extension_value(
        config_desc.extensions(),
        PRODUCT_SECURITY_PATCH,
    )?)
    .context("Android CDI: product Security Patch Level")
}

/// Returns whether the vendor Security Patch Level in the Android CDI is valid
fn validate_android_cdi_vendor_security_patch(config_desc: &dice::ConfigDesc) -> Result<()> {
    validate_security_patch_level_format(get_integer_extension_value(
        config_desc.extensions(),
        VENDOR_SECURITY_PATCH,
    )?)
    .context("Android CDI: vendor Security Patch Level")
}

/// Returns whether the boot Security Patch Level in the Android CDI is valid
fn validate_android_cdi_boot_security_patch(config_desc: &dice::ConfigDesc) -> Result<()> {
    validate_security_patch_level_format(get_integer_extension_value(
        config_desc.extensions(),
        BOOT_SECURITY_PATCH,
    )?)
    .context("Android CDI: boot Security Patch Level")
}

/// Returns whether SDV Boot Mode in the Android CDI is valid
fn validate_android_cdi_sdv_boot_mode(config_desc: &dice::ConfigDesc) -> Result<()> {
    let sdv_boot_mode = get_text_extension_value(config_desc.extensions(), SDV_BOOT_MODE)
        .context("SDV Boot Mode")?;
    if !["locked", "unlocked"].contains(&sdv_boot_mode.as_str()) {
        bail!("Invalid SDV Boot Mode value: {sdv_boot_mode}")
    }
    Ok(())
}

/// Verifies that the security_patch_level is in a YYYYMMDD format.
fn validate_security_patch_level_format(security_patch_level: i128) -> Result<()> {
    let security_patch_level: u64 = security_patch_level.try_into()?;
    let verify_the_day_value = true;
    validate_security_patch_level_format_inner(security_patch_level, verify_the_day_value)
}

/// Verifies that the security_patch_level is in a YYYYMMDD format, but it doesn't verify that the
/// DD section contains a valid day value.
fn validate_security_patch_level_format_without_the_day_value(
    security_patch_level: u64,
) -> Result<()> {
    let verify_the_day_value = false;
    validate_security_patch_level_format_inner(security_patch_level, verify_the_day_value)
}

/// Verifies that the security_patch_level is in a YYYYMMDD format. If the verify_the_day_value is true,
/// then it verifies that the DD section contains a valid date, otherwise it doesn't.
fn validate_security_patch_level_format_inner(
    security_patch_level: u64,
    verify_the_day_value: bool,
) -> Result<()> {
    let year = security_patch_level / 10000;
    // Making the implementation future proof for some time...
    if !(2024..=3000).contains(&year) {
        bail!("Invalid security patch level value");
    }
    let month = security_patch_level / 100 - year * 100;
    // TODO: b/368535554 - verifiy the valid month range, see
    // hardware/interfaces/security/keymint/aidl/vts/functional/KeyMintAidlTestBase.cpp
    if month > 12 {
        bail!("Invalid security patch level value");
    }
    if !verify_the_day_value {
        return Ok(());
    }
    let day = security_patch_level - year * 10000 - month * 100;
    // TODO: b/368535554 - verifiy the valid day range, see
    // hardware/interfaces/security/keymint/aidl/vts/functional/KeyMintAidlTestBase.cpp
    if day > 31 {
        bail!("Invalid security patch level value");
    }
    Ok(())
}

fn get_text_extension_value(config_descriptor: &[(i64, Vec<u8>)], key: i64) -> Result<String> {
    let value = get_extension_value(config_descriptor, key)?;

    let text: String = value
        .as_text()
        .ok_or_else(|| anyhow!("{key} field in the configuration descriptor is not a text"))?
        .into();

    Ok(text)
}

fn get_integer_extension_value(config_descriptor: &[(i64, Vec<u8>)], key: i64) -> Result<i128> {
    let value = get_extension_value(config_descriptor, key)?;

    let integer = value
        .as_integer()
        .ok_or_else(|| anyhow!("{key} field in the configuration descriptor is not an integer"))?;

    Ok(integer.into())
}

fn get_extension_value(config_descriptor: &[(i64, Vec<u8>)], key: i64) -> Result<Value> {
    let (_, value) = config_descriptor
        .iter()
        .find(|(k, _v)| *k == key)
        .ok_or_else(|| anyhow!("Android CDI: required {key} field is missing"))?;

    let mut value_bytes = value.as_slice();
    let value = from_reader(value_bytes.by_ref())?;
    Ok(value)
}

#[test]
fn validates_valid_security_patch_level_format() {
    assert!(validate_security_patch_level_format(20240404).is_ok());
    assert!(validate_security_patch_level_format(20240000).is_ok());
    assert!(validate_security_patch_level_format(20250412).is_ok());
    assert!(validate_security_patch_level_format(20251231).is_ok());
    assert!(validate_security_patch_level_format(22001231).is_ok());
}

#[test]
fn not_validates_ivalid_security_patch_level_format() {
    assert!(validate_security_patch_level_format(2250404).is_err());
    assert!(validate_security_patch_level_format(0).is_err());
    assert!(validate_security_patch_level_format(20240432).is_err());
    assert!(validate_security_patch_level_format(20241304).is_err());
    assert!(validate_security_patch_level_format(30010404).is_err());
    assert!(validate_security_patch_level_format(20230404).is_err());
}

#[test]
fn validates_valid_security_patch_level_format_without_the_day_value() {
    assert!(validate_security_patch_level_format_without_the_day_value(20240404).is_ok());
    assert!(validate_security_patch_level_format_without_the_day_value(20240000).is_ok());
    assert!(validate_security_patch_level_format_without_the_day_value(20250412).is_ok());
    assert!(validate_security_patch_level_format_without_the_day_value(20251231).is_ok());
    assert!(validate_security_patch_level_format_without_the_day_value(22001231).is_ok());
    assert!(validate_security_patch_level_format_without_the_day_value(20240432).is_ok());
}

#[test]
fn not_validates_valid_security_patch_level_format_without_the_day_value() {
    assert!(validate_security_patch_level_format_without_the_day_value(2250404).is_err());
    assert!(validate_security_patch_level_format_without_the_day_value(0).is_err());
    assert!(validate_security_patch_level_format_without_the_day_value(20241304).is_err());
    assert!(validate_security_patch_level_format_without_the_day_value(30010404).is_err());
    assert!(validate_security_patch_level_format_without_the_day_value(20230404).is_err());
}
