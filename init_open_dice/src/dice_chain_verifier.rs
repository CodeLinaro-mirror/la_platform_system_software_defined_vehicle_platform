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

//! Helper functions for the verifying SDV DICE chain

use anyhow::{anyhow, bail, ensure, Context, Result};
use ciborium::{de::from_reader, value::Value};
use diced_open_dice::ID_SIZE;
use hwtrust::dice;
use std::fmt;

mod hwtrust_session;
use hwtrust_session::hwtrust_session;

// From the SDV profile for DICE
const VERIFIED_BOOT_STATE: i64 = -71000;
const BUILD_FINGERPRINT: i64 = -71001;
const SYSTEM_EXT_SECURITY_PATCH: i64 = -71002;
const PRODUCT_SECURITY_PATCH: i64 = -71003;
const VENDOR_SECURITY_PATCH: i64 = -71004;
const BOOT_SECURITY_PATCH: i64 = -71005;
const SDV_BOOT_MODE: i64 = -71006;

const LOCKED: &str = "locked";
const UNLOCKED: &str = "unlocked";
const GREEN: &str = "green";
const YELLOW: &str = "yellow";
const ORANGE: &str = "orange";

/// The SDV Boot Mode
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SdvBootMode {
    /// SDV Boot Mode LOCKED. Members of the SDV Mesh are authenticated. Communication is
    /// encrypted.
    Locked,

    /// SDV Boot Mode LOCKED. Members of the SDV Mesh are not authenticated. Communication
    /// happens in plain text.
    Unlocked,
}

impl From<SdvBootMode> for String {
    fn from(boot_mode: SdvBootMode) -> Self {
        match boot_mode {
            SdvBootMode::Locked => LOCKED.to_owned(),
            SdvBootMode::Unlocked => UNLOCKED.to_owned(),
        }
    }
}

impl From<SdvBootMode> for Value {
    fn from(sdv_boot_mode: SdvBootMode) -> Self {
        Value::Text(sdv_boot_mode.into())
    }
}

impl TryFrom<&str> for SdvBootMode {
    type Error = anyhow::Error;

    fn try_from(string: &str) -> Result<Self, Self::Error> {
        match string {
            LOCKED => Ok(SdvBootMode::Locked),
            UNLOCKED => Ok(SdvBootMode::Unlocked),
            other => Err(anyhow!("Invalid SDV Boot Mode: {other}")),
        }
    }
}

impl TryFrom<Value> for SdvBootMode {
    type Error = anyhow::Error;

    fn try_from(value: Value) -> Result<Self, Self::Error> {
        value.as_text().ok_or_else(|| anyhow!("Text value expected"))?.try_into()
    }
}

/// Android Verified Boot State
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum AndroidVerifiedBootState {
    /// Green
    Green,

    /// Yellow
    Yellow,

    /// Orange
    Orange,
}

impl From<AndroidVerifiedBootState> for String {
    fn from(boot_state: AndroidVerifiedBootState) -> Self {
        boot_state_to_str(&boot_state).to_owned()
    }
}

fn boot_state_to_str(boot_state: &AndroidVerifiedBootState) -> &str {
    match boot_state {
        AndroidVerifiedBootState::Green => GREEN,
        AndroidVerifiedBootState::Yellow => YELLOW,
        AndroidVerifiedBootState::Orange => ORANGE,
    }
}

impl From<AndroidVerifiedBootState> for Value {
    fn from(verified_boot_state: AndroidVerifiedBootState) -> Self {
        Value::Text(verified_boot_state.into())
    }
}

impl TryFrom<&str> for AndroidVerifiedBootState {
    type Error = anyhow::Error;

    fn try_from(string: &str) -> Result<Self, Self::Error> {
        match string {
            GREEN => Ok(AndroidVerifiedBootState::Green),
            YELLOW => Ok(AndroidVerifiedBootState::Yellow),
            ORANGE => Ok(AndroidVerifiedBootState::Orange),
            other => Err(anyhow!("Invalid Android Verified Boot State: {other}")),
        }
    }
}

impl TryFrom<Value> for AndroidVerifiedBootState {
    type Error = anyhow::Error;

    fn try_from(value: Value) -> Result<Self, Self::Error> {
        value.as_text().ok_or_else(|| anyhow!("Text value expected"))?.try_into()
    }
}

impl fmt::Display for AndroidVerifiedBootState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", boot_state_to_str(self))
    }
}

/// A Security Patch Level, expressed date in YYYYMMDD format.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SecurityPatchLevel(u32);

impl From<SecurityPatchLevel> for Value {
    fn from(sec_patch_level: SecurityPatchLevel) -> Self {
        Value::Integer(sec_patch_level.0.into())
    }
}

impl TryFrom<u32> for SecurityPatchLevel {
    type Error = anyhow::Error;

    fn try_from(val: u32) -> Result<Self, Self::Error> {
        validate_security_patch_level_format(val)?;
        Ok(Self(val))
    }
}

impl TryFrom<Value> for SecurityPatchLevel {
    type Error = anyhow::Error;

    fn try_from(val: Value) -> Result<Self, Self::Error> {
        let security_patch_level: u32 =
            val.as_integer().ok_or_else(|| anyhow!("Integer value expected"))?.try_into()?;
        validate_security_patch_level_format(security_patch_level)?;
        Ok(Self(security_patch_level))
    }
}

/// SDV Specific values in the Configuration descriptor and the Component Instance Name from the
/// Android profile for DICE which is not yet covered by diced_open_dice::DiceConfigValues.
#[derive(Clone)]
pub struct SdvConfigValues {
    /// Verified Boot State
    pub verified_boot_state: AndroidVerifiedBootState,
    /// Build Fingerprint
    pub build_fingerprint: String,
    /// system_ext Security Patch Level
    pub system_ext_security_patch: SecurityPatchLevel,
    /// product Security Patch Level
    pub product_security_patch: SecurityPatchLevel,
    /// vendor Security Patch Level
    pub vendor_security_patch: SecurityPatchLevel,
    /// boot Security Patch Level
    pub boot_security_patch: SecurityPatchLevel,
    /// SDV Boot Mode
    pub sdv_boot_mode: SdvBootMode,
}

impl SdvConfigValues {
    /// Creates an SdvConfigValues with sample values.
    pub fn new_with_sample_values() -> Self {
        Self {
            verified_boot_state: AndroidVerifiedBootState::Green,
            build_fingerprint: "a build fingerprint".to_string(),
            // An arbitrary security patch level of the system_ext partition in YYYYMMDD format.
            system_ext_security_patch: 20241105.try_into().unwrap(),
            // An arbitrary security patch level of the product partition in YYYYMMDD format.
            product_security_patch: 20241105.try_into().unwrap(),
            // An arbitrary security patch level of the vendor partition in YYYYMMDD format.
            vendor_security_patch: 20241105.try_into().unwrap(),
            // An arbitrary security patch level of the boot partition in YYYYMMDD format.
            boot_security_patch: 20241105.try_into().unwrap(),
            sdv_boot_mode: SdvBootMode::Locked,
        }
    }

    /// Converts SdvConfigValues into a ciborium Value map
    pub fn to_value_map(self) -> Vec<(Value, Value)> {
        vec![
            (Value::Integer(VERIFIED_BOOT_STATE.into()), self.verified_boot_state.into()),
            (Value::Integer(BUILD_FINGERPRINT.into()), Value::Text(self.build_fingerprint)),
            (
                Value::Integer(SYSTEM_EXT_SECURITY_PATCH.into()),
                self.system_ext_security_patch.into(),
            ),
            (Value::Integer(PRODUCT_SECURITY_PATCH.into()), self.product_security_patch.into()),
            (Value::Integer(VENDOR_SECURITY_PATCH.into()), self.vendor_security_patch.into()),
            (Value::Integer(BOOT_SECURITY_PATCH.into()), self.boot_security_patch.into()),
            (Value::Integer(SDV_BOOT_MODE.into()), self.sdv_boot_mode.into()),
        ]
    }

    /// Creates a SdvConfigValues from a hwtrust::dice::ConfigDesc
    pub fn from_config_desc(config_desc: &dice::ConfigDesc) -> anyhow::Result<Self> {
        let mut verified_boot_state: Option<AndroidVerifiedBootState> = None;
        let mut build_fingerprint: Option<String> = None;
        let mut system_ext_security_patch: Option<SecurityPatchLevel> = None;
        let mut product_security_patch: Option<SecurityPatchLevel> = None;
        let mut vendor_security_patch: Option<SecurityPatchLevel> = None;
        let mut boot_security_patch: Option<SecurityPatchLevel> = None;
        let mut sdv_boot_mode: Option<SdvBootMode> = None;

        for (key, value_vec) in config_desc.extensions() {
            let value: Value = from_reader(value_vec.as_slice())?;
            match *key {
                VERIFIED_BOOT_STATE => {
                    verified_boot_state = Some(value.try_into()?);
                }
                BUILD_FINGERPRINT => {
                    let fingerprint: String =
                        value.as_text().ok_or_else(|| anyhow!("Expected text"))?.try_into()?;
                    validate_build_fingerprint_format(&fingerprint)?;
                    build_fingerprint = Some(fingerprint);
                }
                SYSTEM_EXT_SECURITY_PATCH => {
                    system_ext_security_patch = Some(value.try_into()?);
                }
                PRODUCT_SECURITY_PATCH => {
                    product_security_patch = Some(value.try_into()?);
                }
                VENDOR_SECURITY_PATCH => {
                    vendor_security_patch = Some(value.try_into()?);
                }
                BOOT_SECURITY_PATCH => {
                    boot_security_patch = Some(value.try_into()?);
                }
                SDV_BOOT_MODE => {
                    sdv_boot_mode = Some(value.try_into()?);
                }
                _ => log::debug!("Unknown key value: {key}"),
            };
        }

        Ok(Self {
            verified_boot_state: verified_boot_state
                .ok_or_else(|| anyhow!("Missing verified boot state"))?,
            build_fingerprint: build_fingerprint
                .ok_or_else(|| anyhow!("Missing build fingerprint"))?,
            system_ext_security_patch: system_ext_security_patch
                .ok_or_else(|| anyhow!("Missing system_ext Security Path Level"))?,
            product_security_patch: product_security_patch
                .ok_or_else(|| anyhow!("Missing product Security Path Level"))?,
            vendor_security_patch: vendor_security_patch
                .ok_or_else(|| anyhow!("Missing vendor Security Path Level"))?,
            boot_security_patch: boot_security_patch
                .ok_or_else(|| anyhow!("Missing boot Security Path Level"))?,
            sdv_boot_mode: sdv_boot_mode.ok_or_else(|| anyhow!("Missing SDV Boot Mode"))?,
        })
    }
}

/// Resulting material from a successful verification of a CBOR Android SDV DICE Chain
pub struct VerifiedSdvDiceChain {
    /// The deserialized Android SDV DICE chain
    pub android_sdv_dice_chain: dice::Chain,

    /// Configuration descriptor values of the SDV Profile for DICE present
    /// in the Android HLOS CDI.
    pub sdv_config_values: SdvConfigValues,

    /// The SDV VM instance name.
    /// Taken from the Component Instance Name of the first VM specific CDI layer.
    pub vm_instance_name: String,
}

impl VerifiedSdvDiceChain {
    /// Parses and verifies a CBOR encoded DICE chain according to the Android Profile for DICE.
    pub fn from_cbor(dice_cert_chain: &[u8]) -> anyhow::Result<Self> {
        // Chain::from_cbor() verifies, not just parses the DICE chain, and Session contains the
        // options for the verification.
        let android_sdv_dice_chain = dice::Chain::from_cbor(&hwtrust_session(), dice_cert_chain)?;

        let mut found_rkp_vm_marker = false;
        let mut vm_instance_name: Option<String> = None;
        for payload in android_sdv_dice_chain.payloads().iter() {
            validate_id_hex(payload.issuer()).context("Invalid issuer")?;
            validate_id_hex(payload.subject()).context("Invalid subject")?;

            let config_desc = payload.config_desc();
            // Verifying that the security version field of the configuration descriptor is present
            // in all layers.
            // Note that the android.16 profile version already makes the security version
            // required, and Chain::from_cbor() would verify its presence if Android15 was not
            // allowed in the Options, which would make this check redundant. However, the
            // android.16 profile version is still WIP.
            config_desc
                .security_version()
                .ok_or_else(|| anyhow!("Security Version is required on all layers"))?;

            if config_desc.rkp_vm_marker() {
                ensure!(!found_rkp_vm_marker, "RKP VM Marker must be only set on a single layer");
                found_rkp_vm_marker = true;
            }

            if let Some(component_instance_name) = config_desc.component_instance_name() {
                if let Some(ref previous_vm_instance_name) = vm_instance_name {
                    ensure!(
                        previous_vm_instance_name == component_instance_name,
                        "The Component Instance Names must match within the chain"
                    );
                } else {
                    vm_instance_name = Some(component_instance_name.to_owned());
                }
            }
        }

        // The RKP VM marker must be included as early as possible after the point of divergence
        // between TEE and non-TEE components (i.e. the Android SDV DICE chain) in the DICE chain,
        // prior to loading the Android Bootloader (ABL).
        ensure!(
            found_rkp_vm_marker,
            "RKP VM Marker is required on the first layer after the point of divergence from the TEE components"
        );

        let vm_instance_name = vm_instance_name.ok_or_else(|| {
            anyhow!("Component Instance Name is required on the first VM specific layer")
        })?;
        ensure!(!vm_instance_name.is_empty(), "Component Instance Name cannot be empty");

        // The Android CDI's configuration descriptor is the last in the payloads array.
        let android_cdi_configuration_descriptor = android_sdv_dice_chain
            .payloads()
            .last()
            .ok_or_else(|| anyhow!("DICE chain is required"))?
            .config_desc();

        validate_android_cdi_component_version(android_cdi_configuration_descriptor)?;
        validate_android_cdi_security_version(android_cdi_configuration_descriptor)?;

        let sdv_config_values =
            SdvConfigValues::from_config_desc(android_cdi_configuration_descriptor)?;

        Ok(VerifiedSdvDiceChain { android_sdv_dice_chain, sdv_config_values, vm_instance_name })
    }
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
    let verify_the_day_value = false;
    validate_security_patch_level_format_inner(security_version.try_into()?, verify_the_day_value)
        .context("Android CDI: Invalid Security Version")
}

/// Verifies that the security_patch_level is in a YYYYMMDD format.
fn validate_security_patch_level_format(security_patch_level: u32) -> Result<()> {
    let verify_the_day_value = true;
    validate_security_patch_level_format_inner(security_patch_level, verify_the_day_value)
}

/// Verifies that the security_patch_level is in a YYYYMMDD format. If the verify_the_day_value is true,
/// then it verifies that the DD section contains a valid date, otherwise it doesn't.
fn validate_security_patch_level_format_inner(
    security_patch_level: u32,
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

fn validate_build_fingerprint_format(val: &str) -> anyhow::Result<()> {
    // TODO: b/368535554 - Do stricter validation on the build fingerprint
    ensure!(!val.is_empty(), "The build fingerprint cannot be empty");
    Ok(())
}

/// Validates that the given string is a lower-case hex encoding of
/// a value mathing the size of a UDS_ID or a CDI_ID.
pub fn validate_id_hex(id_hex: &str) -> Result<()> {
    let id = hex::decode(id_hex).context("{id_hex} is not a hex encoded value")?;
    ensure!(id.len() == ID_SIZE, "hex encoded value {id_hex} has an invalid size");
    ensure!(
        id_hex.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit()),
        "{id_hex} is not a lower case hex encoded value"
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use sample_dice_handover::SdvDiceArtifactsBuilder;
    // Representing a binary value as a hex string takes twice as much space.
    const ID_SIZE_HEX: usize = ID_SIZE * 2;

    fn create_sdv_dice_chain() -> anyhow::Result<Vec<u8>> {
        let dice_artifacts = SdvDiceArtifactsBuilder::new_with_sample_values().build()?;

        Ok(dice_artifacts.dice_chain().to_vec())
    }

    #[test]
    fn security_patch_level_ok() -> anyhow::Result<()> {
        SecurityPatchLevel::try_from(20240404)?;
        SecurityPatchLevel::try_from(20240000)?;
        SecurityPatchLevel::try_from(20250412)?;
        SecurityPatchLevel::try_from(20251231)?;
        SecurityPatchLevel::try_from(22001231)?;
        Ok(())
    }

    #[test]
    fn security_patch_level_err() {
        SecurityPatchLevel::try_from(2250404).unwrap_err();
        SecurityPatchLevel::try_from(0).unwrap_err();
        SecurityPatchLevel::try_from(20240432).unwrap_err();
        SecurityPatchLevel::try_from(20241304).unwrap_err();
        SecurityPatchLevel::try_from(30010404).unwrap_err();
        SecurityPatchLevel::try_from(20230404).unwrap_err();
    }

    #[test]
    fn valid_security_patch_level_format_without_the_day_value() -> anyhow::Result<()> {
        let verify_the_day_value = false;
        validate_security_patch_level_format_inner(20240404, verify_the_day_value)?;
        validate_security_patch_level_format_inner(20240000, verify_the_day_value)?;
        validate_security_patch_level_format_inner(20250412, verify_the_day_value)?;
        validate_security_patch_level_format_inner(20251231, verify_the_day_value)?;
        validate_security_patch_level_format_inner(22001231, verify_the_day_value)?;
        validate_security_patch_level_format_inner(20240432, verify_the_day_value)?;
        Ok(())
    }

    #[test]
    fn invalid_security_patch_level_format_without_the_day_value() {
        let verify_the_day_value = false;
        validate_security_patch_level_format_inner(2250404, verify_the_day_value).unwrap_err();
        validate_security_patch_level_format_inner(0, verify_the_day_value).unwrap_err();
        validate_security_patch_level_format_inner(20241304, verify_the_day_value).unwrap_err();
        validate_security_patch_level_format_inner(30010404, verify_the_day_value).unwrap_err();
        validate_security_patch_level_format_inner(20230404, verify_the_day_value).unwrap_err();
    }

    #[test]
    fn sdv_boot_mode_into_value() {
        assert_eq!(Value::Text(LOCKED.to_owned()), Value::from(SdvBootMode::Locked));
        assert_eq!(Value::Text(UNLOCKED.to_owned()), Value::from(SdvBootMode::Unlocked));
    }

    #[test]
    fn sdv_boot_mode_from_str_err() {
        assert!(SdvBootMode::try_from("foo").is_err());
    }

    #[test]
    fn sdv_boot_mode_from_str_ok() -> anyhow::Result<()> {
        assert_eq!(SdvBootMode::Locked, SdvBootMode::try_from(LOCKED)?);
        assert_eq!(SdvBootMode::Unlocked, SdvBootMode::try_from(UNLOCKED)?);
        Ok(())
    }

    #[test]
    fn sdv_boot_mode_from_value_err() {
        assert!(SdvBootMode::try_from(Value::Integer(1.into())).is_err());
    }

    #[test]
    fn sdv_boot_mode_from_value_ok() -> anyhow::Result<()> {
        assert_eq!(SdvBootMode::Locked, SdvBootMode::try_from(Value::Text(LOCKED.to_owned()))?);
        assert_eq!(SdvBootMode::Unlocked, SdvBootMode::try_from(Value::Text(UNLOCKED.to_owned()))?);
        Ok(())
    }

    #[test]
    fn android_verified_boot_state_into_value() {
        assert_eq!(Value::Text(GREEN.to_owned()), Value::from(AndroidVerifiedBootState::Green));
        assert_eq!(Value::Text(YELLOW.to_owned()), Value::from(AndroidVerifiedBootState::Yellow));
        assert_eq!(Value::Text(ORANGE.to_owned()), Value::from(AndroidVerifiedBootState::Orange));
    }

    #[test]
    fn android_verified_boot_state_from_str_err() {
        assert!(AndroidVerifiedBootState::try_from("foo").is_err());
    }

    #[test]
    fn android_verified_boot_state_from_str_ok() -> anyhow::Result<()> {
        assert_eq!(AndroidVerifiedBootState::Green, AndroidVerifiedBootState::try_from(GREEN)?);
        assert_eq!(AndroidVerifiedBootState::Yellow, AndroidVerifiedBootState::try_from(YELLOW)?);
        assert_eq!(AndroidVerifiedBootState::Orange, AndroidVerifiedBootState::try_from(ORANGE)?);
        Ok(())
    }

    #[test]
    fn android_verified_boot_state_from_value_ok() -> anyhow::Result<()> {
        assert_eq!(
            AndroidVerifiedBootState::Green,
            AndroidVerifiedBootState::try_from(Value::Text(GREEN.to_owned()))?
        );
        assert_eq!(
            AndroidVerifiedBootState::Yellow,
            AndroidVerifiedBootState::try_from(Value::Text(YELLOW.to_owned()))?
        );
        assert_eq!(
            AndroidVerifiedBootState::Orange,
            AndroidVerifiedBootState::try_from(Value::Text(ORANGE.to_owned()))?
        );
        Ok(())
    }

    #[test]
    fn android_verified_boot_state_from_value_err() {
        assert!(AndroidVerifiedBootState::try_from(Value::Integer(1.into())).is_err());
    }

    #[test]
    fn android_verified_boot_state_display() {
        assert_eq!(GREEN.to_owned(), format!("{}", AndroidVerifiedBootState::Green));
        assert_eq!(YELLOW.to_owned(), format!("{}", AndroidVerifiedBootState::Yellow));
        assert_eq!(ORANGE.to_owned(), format!("{}", AndroidVerifiedBootState::Orange));
    }

    #[test]
    fn security_patch_level_from_value_ok() -> anyhow::Result<()> {
        assert_eq!(
            SecurityPatchLevel(20240404),
            SecurityPatchLevel::try_from(Value::Integer(20240404.into()))?
        );
        Ok(())
    }

    #[test]
    fn security_patch_level_from_value_err() {
        assert!(SecurityPatchLevel::try_from(Value::Integer(20230404.into())).is_err());
        assert!(SecurityPatchLevel::try_from(Value::Text("foo".to_owned())).is_err());
    }

    #[test]
    fn validate_build_fingerprint_format_ok() -> anyhow::Result<()> {
        validate_build_fingerprint_format("some_fingerprint")
    }

    #[test]
    fn validate_build_fingerprint_format_err() {
        assert!(validate_build_fingerprint_format("").is_err());
    }

    #[test]
    fn subject_or_issuer_ok() -> anyhow::Result<()> {
        validate_id_hex(&String::from_utf8(vec![b'a'; ID_SIZE_HEX])?)?;
        validate_id_hex(&String::from_utf8(vec![b'0'; ID_SIZE_HEX])?)?;
        Ok(())
    }

    #[test]
    fn subject_or_issuer_err() -> anyhow::Result<()> {
        let validate = |v| -> anyhow::Result<()> { validate_id_hex(&String::from_utf8(v)?) };

        // Inalid size
        assert!(validate(vec![b'a'; ID_SIZE_HEX - 2]).is_err());
        assert!(validate(vec![b'a'; ID_SIZE_HEX + 2]).is_err());
        // Not a hex encoded value
        assert!(validate(vec![b'a'; ID_SIZE_HEX - 1]).is_err());
        assert!(validate(vec![b'a'; ID_SIZE_HEX + 1]).is_err());
        assert!(validate(vec![b'g'; ID_SIZE_HEX]).is_err());
        // Inalid size
        assert!(validate(vec![]).is_err());
        // Not a lower case hex encoded value
        assert!(validate(vec![b'A'; ID_SIZE_HEX]).is_err());
        Ok(())
    }

    #[test]
    fn verifies_valid_sdv_dice_chain() -> anyhow::Result<()> {
        let dice_chain = create_sdv_dice_chain()?;
        VerifiedSdvDiceChain::from_cbor(&dice_chain)?;
        Ok(())
    }
}
