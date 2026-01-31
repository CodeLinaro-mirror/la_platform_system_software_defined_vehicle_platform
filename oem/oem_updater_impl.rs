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

//! Defines the oem updater implementation.

pub mod oem_update_state;
pub mod oem_updater_error;

use crate::oem_update_state::{UpdateState, UpdateStatus};
use crate::oem_updater_error::OemUpdaterError;

use log::{error, info};
#[cfg(not(test))]
use rustutils::android::system_properties;
use std::convert::{Into, TryFrom};
use std::fmt::{self, Debug};
use std::fs::{read_to_string, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Duration;

const OEM_AB_UPDATE_PATH: &str = "/oem_ab_updates";
const ACTIVE_SLOT_FILE_PATH: &str = "/oem_ab_metadata/active_slot";
const UPDATE_STATE_PATH: &str = "/oem_ab_metadata/update_state";
const ACTIVE_OEM_SLOT_PROPERTY: &str = "persist.sdv.active_oem_slot";
// TODO(b/379199763): Determine if this read-only property can be set by the bootloader instead.
const CURRENT_OEM_SLOT_PROPERTY: &str = "ro.sdv.current_oem_slot";
const OEM_OLD_BOOT_ID_PROPERTY: &str = "persist.sdv.oem_old_boot_id";
const PROC_FS_BOOT_ID_PATH: &str = "/proc/sys/kernel/random/boot_id";
const MOUNT_TIMEOUT: Duration = Duration::from_secs(5);
#[cfg(test)]
const OEM_UPDATE_STATE_PROPERTY: &str = "persist.sdv.oem_update_state";

/// Oem Updater Implementation
pub struct OemUpdaterImpl {
    system_properties: Arc<dyn SystemProperties>,
    metadata_writer: Arc<dyn MetadataWriter>,
    update_status: Mutex<UpdateStatus>,
}

impl OemUpdaterImpl {
    /// OemUpdaterImpl constructor
    pub fn new(
        system_properties: Option<Arc<dyn SystemProperties>>,
        metadata_writer: Option<Arc<dyn MetadataWriter>>,
    ) -> Result<Self, OemUpdaterError> {
        let system_properties = system_properties.unwrap_or_else(|| Arc::new(OemSystemProperties));
        let did_system_reboot = Self::did_system_reboot(system_properties.clone())?;

        // Ensure that the current update status is initialized correctly. Otherwise, notify the caller that the OemUpdaterImpl failed to initialize.
        let update_status = UpdateStatus::new(Some(system_properties.clone()), did_system_reboot)
            .map_err(|e| OemUpdaterError::InitializationError(Box::new(e)))?;

        let oem_updater_impl = OemUpdaterImpl {
            system_properties,
            metadata_writer: metadata_writer.unwrap_or_else(|| Arc::new(MetadataWriterImpl)),
            update_status: update_status.into(),
        };

        oem_updater_impl.metadata_writer.write_active_slot(oem_updater_impl.get_active_slot()?)?;
        Ok(oem_updater_impl)
    }

    /// Prepare for an oem partition update.
    /// Return a writable path that can be updated.
    pub fn prepare(&self) -> Result<PathBuf, OemUpdaterError> {
        let mut update_status = self.update_status.lock().unwrap();
        update_status.update(UpdateState::Prepare)?;

        let target_path = Path::new(OEM_AB_UPDATE_PATH);

        // After the update state has been updated to Prepare, the /oem_ab_updates directory will be mounted.
        Self::wait_for_mount(target_path, MOUNT_TIMEOUT)?;

        self.metadata_writer.write_update_state(UpdateState::Prepare, UPDATE_STATE_PATH)?;
        Ok(target_path.to_path_buf())
    }

    /// Activate an oem partition update.
    pub fn activate(&self) -> Result<(), OemUpdaterError> {
        let mut update_status = self.update_status.lock().unwrap();
        update_status.update(UpdateState::Active)?;

        if let Err(err) = self.get_current_slot() {
            error!("Error getting current slot: {err}");
        } else {
            let current_slot = self.get_current_slot().unwrap();
            let active_slot = current_slot.get_other_slot();

            self.system_properties.write(ACTIVE_OEM_SLOT_PROPERTY, &active_slot.to_string())?;
            self.metadata_writer.write_active_slot(self.get_active_slot()?)?;
        }

        self.metadata_writer.write_update_state(UpdateState::ActivePreReboot, UPDATE_STATE_PATH)?;
        update_status.update(UpdateState::ActivePreReboot)?;

        Ok(())
    }

    /// Commit an oem partition update after verification.
    pub fn commit(&self) -> Result<(), OemUpdaterError> {
        let mut update_status = self.update_status.lock().unwrap();
        update_status.update(UpdateState::Commit)?;
        update_status.update(UpdateState::Ready)?;
        self.metadata_writer.write_update_state(UpdateState::Ready, UPDATE_STATE_PATH)?;

        Ok(())
    }

    /// Rollback the previous oem partition update.
    pub fn rollback(&self) -> Result<(), OemUpdaterError> {
        let mut update_status = self.update_status.lock().unwrap();
        let current_state = update_status.get_current_state()?;

        match current_state {
            UpdateState::Active | UpdateState::ActivePreReboot | UpdateState::ActivePostReboot => {
                // It's possible that the active and current slot are the same, indicating that the active slot failed to be updated.
                let active_slot = self.get_active_slot()?;
                let current_slot = self.get_current_slot()?;

                if active_slot == current_slot && current_state != UpdateState::ActivePostReboot {
                    info!("Active and current slot are both {:?}, no swapping of active slot required.", active_slot.as_str());
                } else {
                    // The active slot has been switched and must be swapped.
                    self.system_properties.write(
                        ACTIVE_OEM_SLOT_PROPERTY,
                        &active_slot.get_other_slot().to_string(),
                    )?;
                }

                // If in ActivePostReboot, set the state to RollbackReboot and wait for a reboot.
                if current_state == UpdateState::ActivePostReboot {
                    update_status.update(UpdateState::RollbackReboot)?;

                    self.metadata_writer
                        .write_update_state(UpdateState::RollbackReboot, UPDATE_STATE_PATH)?;
                    return Ok(());
                }
            }
            _ => {}
        }

        update_status.update(UpdateState::Rollback)?;
        update_status.update(UpdateState::Ready)?;
        self.metadata_writer.write_update_state(UpdateState::Ready, UPDATE_STATE_PATH)?;
        Ok(())
    }

    /// Return the active oem partition slot.
    pub fn get_active_slot(&self) -> Result<Slot, OemUpdaterError> {
        let slot = self.system_properties.read(ACTIVE_OEM_SLOT_PROPERTY)?;

        Slot::try_from(slot.as_str())
    }

    /// Return the current oem partition slot.
    pub fn get_current_slot(&self) -> Result<Slot, OemUpdaterError> {
        let slot = self.system_properties.read(CURRENT_OEM_SLOT_PROPERTY)?;

        Slot::try_from(slot.as_str())
    }

    /// Return the current update state.
    pub fn get_current_state(&self) -> Result<UpdateState, OemUpdaterError> {
        let update_status = self.update_status.lock().unwrap();
        update_status.get_current_state()
    }

    fn wait_for_mount(path: &Path, timeout: Duration) -> Result<(), OemUpdaterError> {
        let start_time = std::time::Instant::now();

        while start_time.elapsed() < timeout {
            if path.exists() {
                return Ok(());
            }
            std::thread::sleep(Duration::from_millis(100));
        }

        Err(OemUpdaterError::MountError { path: path.display().to_string() })
    }

    fn did_system_reboot(
        system_properties: Arc<dyn SystemProperties>,
    ) -> Result<bool, OemUpdaterError> {
        let boot_id =
            read_to_string(PROC_FS_BOOT_ID_PATH).map_err(|e| OemUpdaterError::IoError {
                path_name: PROC_FS_BOOT_ID_PATH.to_string(),
                source: Box::new(e),
            })?;

        let old_boot_id = match system_properties.read(OEM_OLD_BOOT_ID_PROPERTY) {
            Ok(value) => value,
            Err(OemUpdaterError::PropertyNotDefined { property_name: _ }) => {
                info!(
                    "The old boot id is not set, setting {OEM_OLD_BOOT_ID_PROPERTY:?} to {boot_id:?}"
                );
                system_properties.write(OEM_OLD_BOOT_ID_PROPERTY, boot_id.as_str())?;
                return Ok(true);
            }
            Err(e) => return Err(e),
        };

        if boot_id != old_boot_id {
            info!("Setting old boot id to current boot id: {boot_id:?}");
            system_properties.write(OEM_OLD_BOOT_ID_PROPERTY, boot_id.as_str())?;
            Ok(true)
        } else {
            Ok(false)
        }
    }
}

/// oem partition slot.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Slot {
    /// A
    A,
    /// B
    B,
}

impl fmt::Display for Slot {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.as_str())
    }
}

impl TryFrom<&str> for Slot {
    type Error = OemUpdaterError;

    fn try_from(slot_name: &str) -> Result<Self, Self::Error> {
        match slot_name {
            "a" => Ok(Slot::A),
            "b" => Ok(Slot::B),
            _ => Err(OemUpdaterError::InvalidSlotError { slot_name: slot_name.to_string() }),
        }
    }
}

impl Slot {
    fn get_other_slot(&self) -> Slot {
        match self {
            Slot::A => Slot::B,
            Slot::B => Slot::A,
        }
    }

    fn as_str(&self) -> &'static str {
        match self {
            Slot::A => "a",
            Slot::B => "b",
        }
    }
}

/// Wrapper used to read system properties.
pub trait SystemProperties: Send + Sync {
    /// Read given system property.
    fn read(&self, property_name: &str) -> Result<String, OemUpdaterError>;
    /// Write value to given system property.
    fn write(&self, property_name: &str, value: &str) -> Result<(), OemUpdaterError>;
}

#[derive(Clone)]
pub(crate) struct OemSystemProperties;

impl SystemProperties for OemSystemProperties {
    fn read(&self, property_name: &str) -> Result<String, OemUpdaterError> {
        let result = system_properties::read(property_name).map_err(|e| {
            error!("Failed to read: {property_name} due to {e}");
            OemUpdaterError::PropertyReadError {
                property_name: property_name.to_string(),
                source: Box::new(e),
            }
        });

        match result {
            Ok(Some(value)) => Ok(value),
            Ok(None) => Err(OemUpdaterError::PropertyNotDefined {
                property_name: property_name.to_string(),
            }),
            Err(e) => Err(e),
        }
    }

    fn write(&self, property_name: &str, value: &str) -> Result<(), OemUpdaterError> {
        system_properties::write(property_name, value).map_err(|e| {
            error!("Failed to write {value} to {property_name} due to {e}");
            OemUpdaterError::PropertyWriteError {
                property_name: property_name.to_string(),
                value: value.to_string(),
                source: Box::new(e),
            }
        })
    }
}

/// Wrapper used to write metadata disk.
#[mockall::automock]
pub trait MetadataWriter: Send + Sync {
    /// Write update status.
    fn write_update_state(
        &self,
        update_state: UpdateState,
        file_path: &str,
    ) -> Result<(), OemUpdaterError>;

    /// Write active slot.
    fn write_active_slot(&self, slot: Slot) -> Result<(), OemUpdaterError>;
}

struct MetadataWriterImpl;

impl MetadataWriter for MetadataWriterImpl {
    fn write_update_state(
        &self,
        update_state: UpdateState,
        file_path: &str,
    ) -> Result<(), OemUpdaterError> {
        let update_state_str: &str = update_state.into();
        let mut file =
            OpenOptions::new().write(true).create(true).truncate(true).open(file_path).map_err(
                |e| OemUpdaterError::IoError {
                    path_name: file_path.to_string(),
                    source: Box::new(e),
                },
            )?;

        write!(file, "{update_state_str}").map_err(|e| OemUpdaterError::IoError {
            path_name: file_path.to_string(),
            source: Box::new(e),
        })?;

        Ok(())
    }

    fn write_active_slot(&self, active_slot: Slot) -> Result<(), OemUpdaterError> {
        let mut file = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(true)
            .open(ACTIVE_SLOT_FILE_PATH)
            .map_err(|e| OemUpdaterError::IoError {
                path_name: ACTIVE_SLOT_FILE_PATH.to_string(),
                source: Box::new(e),
            })?;

        write!(file, "{active_slot}").map_err(|e| OemUpdaterError::IoError {
            path_name: ACTIVE_SLOT_FILE_PATH.to_string(),
            source: Box::new(e),
        })?;

        Ok(())
    }
}

#[cfg(test)]
pub mod system_properties {
    use std::io::{Error, Result};
    use std::sync::atomic::{AtomicBool, Ordering};

    static SHOULD_READ_FAIL: AtomicBool = AtomicBool::new(false);
    static SHOULD_WRITE_FAIL: AtomicBool = AtomicBool::new(false);
    static SHOULD_READ_RETURN_NONE: AtomicBool = AtomicBool::new(false);

    pub fn set_read_should_fail(fail: bool) {
        SHOULD_READ_FAIL.store(fail, Ordering::Relaxed);
    }
    pub fn set_read_should_return_none(none: bool) {
        SHOULD_READ_RETURN_NONE.store(none, Ordering::Relaxed);
    }
    pub fn set_write_should_fail(fail: bool) {
        SHOULD_WRITE_FAIL.store(fail, Ordering::Relaxed);
    }

    pub fn read(_property_name: &str) -> Result<Option<String>> {
        if SHOULD_READ_FAIL.load(Ordering::Relaxed) {
            Err(Error::other("Simulated read error"))
        } else if SHOULD_READ_RETURN_NONE.load(Ordering::Relaxed) {
            Ok(None)
        } else {
            Ok(Some("dummy_value".to_string()))
        }
    }

    pub fn write(_property_name: &str, _value: &str) -> Result<()> {
        if SHOULD_WRITE_FAIL.load(Ordering::Relaxed) {
            Err(Error::other("Simulated write error"))
        } else {
            Ok(())
        }
    }
}

#[cfg(test)]
mod tests {
    use self::oem_update_state::UpdateState;
    use super::*;
    use maplit::hashmap;
    use mockall::{mock, predicate::*};
    use std::collections::HashMap;
    use std::fs;
    use std::sync::Arc;

    fn get_test_boot_id() -> String {
        fs::read_to_string(PROC_FS_BOOT_ID_PATH).unwrap_or_else(|_| "test_boot_id".to_string())
    }

    #[derive(Clone, Debug)]
    pub struct InMemorySystemProperties {
        properties: Arc<Mutex<HashMap<String, String>>>,
    }

    impl InMemorySystemProperties {
        pub fn new(initial_props: HashMap<String, String>) -> Self {
            InMemorySystemProperties { properties: Arc::new(Mutex::new(initial_props)) }
        }
        pub fn get_property(&self, key: &str) -> Option<String> {
            self.properties.lock().unwrap().get(key).cloned()
        }
        pub fn set_property(&self, key: &str, value: &str) {
            self.properties.lock().unwrap().insert(key.to_string(), value.to_string());
        }
    }

    impl SystemProperties for InMemorySystemProperties {
        fn read(&self, property_name: &str) -> Result<String, OemUpdaterError> {
            let props = self.properties.lock().unwrap();
            match props.get(property_name) {
                Some(value) => Ok(value.clone()),
                None => Err(OemUpdaterError::PropertyNotDefined {
                    property_name: property_name.to_string(),
                }),
            }
        }
        fn write(&self, property_name: &str, value: &str) -> Result<(), OemUpdaterError> {
            let mut props = self.properties.lock().unwrap();
            props.insert(property_name.to_string(), value.to_string());
            Ok(())
        }
    }

    mock! {
        pub TestSystemProperties {}
        impl SystemProperties for TestSystemProperties {
            fn read(&self, property_name: &str) -> Result<String, OemUpdaterError>;
            fn write(&self, property_name: &str, value: &str) -> Result<(), OemUpdaterError>;
        }
    }

    #[test]
    fn test_oem_updater_impl_new_success() {
        let current_boot_id = get_test_boot_id();
        let system_properties = Arc::new(InMemorySystemProperties::new(hashmap! {
            OEM_OLD_BOOT_ID_PROPERTY.to_string() => "old_boot_id".to_string(),
            ACTIVE_OEM_SLOT_PROPERTY.to_string() => "a".to_string(),
        }));
        let mut mock_metadata_writer = MockMetadataWriter::new();
        mock_metadata_writer
            .expect_write_active_slot()
            .with(eq(Slot::A))
            .times(1)
            .returning(|_| Ok(()));

        let result = OemUpdaterImpl::new(
            Some(system_properties.clone()),
            Some(Arc::new(mock_metadata_writer)),
        );

        assert!(result.is_ok(), "OemUpdaterImpl::new failed: {:?}", result.err());
        assert_eq!(
            system_properties.get_property(OEM_OLD_BOOT_ID_PROPERTY).unwrap(),
            current_boot_id
        );
        assert_eq!(system_properties.get_property(OEM_UPDATE_STATE_PROPERTY).unwrap(), "Ready");
    }

    #[test]
    fn test_oem_updater_impl_new_with_none_metadata_writer() {
        let current_boot_id = get_test_boot_id();
        let system_properties = Arc::new(InMemorySystemProperties::new(hashmap! {
            OEM_OLD_BOOT_ID_PROPERTY.to_string() => "old_boot_id".to_string(),
            ACTIVE_OEM_SLOT_PROPERTY.to_string() => "a".to_string(),
        }));

        let result = OemUpdaterImpl::new(Some(system_properties.clone()), None);

        match result {
            Err(OemUpdaterError::IoError { path_name, .. }) => {
                assert_eq!(path_name, ACTIVE_SLOT_FILE_PATH);
            }
            Err(res) => panic!("Expected an IoError, got {res:?}"),
            Ok(_) => panic!("OemUpdaterImpl::new succeeded unexpectedly"),
        }
        assert_eq!(
            system_properties.get_property(OEM_OLD_BOOT_ID_PROPERTY).unwrap(),
            current_boot_id
        );
        assert_eq!(system_properties.get_property(OEM_UPDATE_STATE_PROPERTY).unwrap(), "Ready");
    }

    #[test]
    fn test_prepare_fails_on_mount_timeout() {
        let system_properties = Arc::new(InMemorySystemProperties::new(hashmap! {
            OEM_OLD_BOOT_ID_PROPERTY.to_string() => get_test_boot_id(),
            OEM_UPDATE_STATE_PROPERTY.to_string() => "Ready".to_string(),
            ACTIVE_OEM_SLOT_PROPERTY.to_string() => "a".to_string(),
        }));
        let mut mock_metadata_writer = MockMetadataWriter::new();
        mock_metadata_writer.expect_write_active_slot().with(eq(Slot::A)).returning(|_| Ok(()));
        let oem_updater = OemUpdaterImpl::new(
            Some(system_properties.clone()),
            Some(Arc::new(mock_metadata_writer)),
        )
        .unwrap();

        let result = oem_updater.prepare();

        match result {
            Err(OemUpdaterError::MountError { path }) => assert_eq!(path, OEM_AB_UPDATE_PATH),
            Err(res) => panic!("Expected a MountError, got {res:?}"),
            Ok(_) => panic!("OemUpdaterImpl::new succeeded unexpectedly"),
        }
        assert_eq!(system_properties.get_property(OEM_UPDATE_STATE_PROPERTY).unwrap(), "Prepare");
    }

    #[test]
    fn test_activate_success() {
        let system_properties = Arc::new(InMemorySystemProperties::new(hashmap! {
            OEM_OLD_BOOT_ID_PROPERTY.to_string() => get_test_boot_id(),
            OEM_UPDATE_STATE_PROPERTY.to_string() => "Prepare".to_string(),
            ACTIVE_OEM_SLOT_PROPERTY.to_string() => "a".to_string(),
            CURRENT_OEM_SLOT_PROPERTY.to_string() => "a".to_string(),
        }));
        let mut mock_metadata_writer = MockMetadataWriter::new();
        mock_metadata_writer
            .expect_write_active_slot()
            .with(eq(Slot::A))
            .times(1)
            .returning(|_| Ok(()));
        mock_metadata_writer
            .expect_write_active_slot()
            .with(eq(Slot::B))
            .times(1)
            .returning(|_| Ok(()));
        mock_metadata_writer
            .expect_write_update_state()
            .with(eq(UpdateState::ActivePreReboot), eq(UPDATE_STATE_PATH))
            .times(1)
            .returning(|_, _| Ok(()));
        let oem_updater = OemUpdaterImpl::new(
            Some(system_properties.clone()),
            Some(Arc::new(mock_metadata_writer)),
        )
        .unwrap();

        let result = oem_updater.activate();

        assert!(result.is_ok(), "activate failed: {:?}", result.err());
        assert_eq!(system_properties.get_property(ACTIVE_OEM_SLOT_PROPERTY).unwrap(), "b");
        assert_eq!(
            system_properties.get_property(OEM_UPDATE_STATE_PROPERTY).unwrap(),
            "ActivePreReboot"
        );
    }

    #[test]
    fn test_commit_success() {
        let system_properties = Arc::new(InMemorySystemProperties::new(hashmap! {
            OEM_OLD_BOOT_ID_PROPERTY.to_string() => get_test_boot_id(),
            OEM_UPDATE_STATE_PROPERTY.to_string() => "ActivePostReboot".to_string(),
            ACTIVE_OEM_SLOT_PROPERTY.to_string() => "b".to_string(),
        }));
        let mut mock_metadata_writer = MockMetadataWriter::new();
        mock_metadata_writer.expect_write_active_slot().with(eq(Slot::B)).returning(|_| Ok(()));
        mock_metadata_writer
            .expect_write_update_state()
            .with(eq(UpdateState::Ready), eq(UPDATE_STATE_PATH))
            .times(1)
            .returning(|_, _| Ok(()));
        let oem_updater = OemUpdaterImpl::new(
            Some(system_properties.clone()),
            Some(Arc::new(mock_metadata_writer)),
        )
        .unwrap();

        let result = oem_updater.commit();

        assert!(result.is_ok(), "commit failed: {:?}", result.err());
        assert_eq!(system_properties.get_property(OEM_UPDATE_STATE_PROPERTY).unwrap(), "Ready");
    }

    #[test]
    fn test_rollback_from_ready_state_expects_error() {
        let system_properties = Arc::new(InMemorySystemProperties::new(hashmap! {
            OEM_OLD_BOOT_ID_PROPERTY.to_string() => get_test_boot_id(),
            OEM_UPDATE_STATE_PROPERTY.to_string() => "Ready".to_string(),
            ACTIVE_OEM_SLOT_PROPERTY.to_string() => "a".to_string(),
        }));
        let mut mock_metadata_writer = MockMetadataWriter::new();
        mock_metadata_writer.expect_write_active_slot().with(eq(Slot::A)).returning(|_| Ok(()));
        let oem_updater = OemUpdaterImpl::new(
            Some(system_properties.clone()),
            Some(Arc::new(mock_metadata_writer)),
        )
        .unwrap();

        let result = oem_updater.rollback();

        assert!(result.is_err(), "Rollback from Ready state should result in an error.");
        assert_eq!(system_properties.get_property(OEM_UPDATE_STATE_PROPERTY).unwrap(), "Ready");
    }

    #[test]
    fn test_rollback_from_active_post_reboot_with_swap() {
        let old_boot_id = "old_boot_id_for_reboot_test";
        let new_boot_id = get_test_boot_id();
        assert_ne!(old_boot_id, new_boot_id, "Test requires different boot IDs");
        let system_properties = Arc::new(InMemorySystemProperties::new(hashmap! {
            OEM_OLD_BOOT_ID_PROPERTY.to_string() => old_boot_id.to_string(),
            OEM_UPDATE_STATE_PROPERTY.to_string() => "ActivePreReboot".to_string(),
            ACTIVE_OEM_SLOT_PROPERTY.to_string() => "b".to_string(),
            CURRENT_OEM_SLOT_PROPERTY.to_string() => "a".to_string(),
        }));
        let mut mock_metadata_writer = MockMetadataWriter::new();
        mock_metadata_writer
            .expect_write_active_slot()
            .with(eq(Slot::B))
            .times(1)
            .returning(|_| Ok(()));
        mock_metadata_writer
            .expect_write_update_state()
            .with(eq(UpdateState::RollbackReboot), eq(UPDATE_STATE_PATH))
            .times(1)
            .returning(|_, _| Ok(()));

        let oem_updater = OemUpdaterImpl::new(
            Some(system_properties.clone()),
            Some(Arc::new(mock_metadata_writer)),
        )
        .unwrap();

        assert_eq!(system_properties.get_property(OEM_OLD_BOOT_ID_PROPERTY).unwrap(), new_boot_id);
        assert_eq!(
            system_properties.get_property(OEM_UPDATE_STATE_PROPERTY).unwrap(),
            "ActivePostReboot"
        );

        let result = oem_updater.rollback();

        assert!(result.is_ok(), "rollback failed: {:?}", result.err());
        assert_eq!(system_properties.get_property(ACTIVE_OEM_SLOT_PROPERTY).unwrap(), "a");
        assert_eq!(
            system_properties.get_property(OEM_UPDATE_STATE_PROPERTY).unwrap(),
            "RollbackReboot"
        );
    }

    #[test]
    fn test_rollback_from_active_pre_reboot_with_swap() {
        let system_properties = Arc::new(InMemorySystemProperties::new(hashmap! {
            OEM_OLD_BOOT_ID_PROPERTY.to_string() => get_test_boot_id(),
            OEM_UPDATE_STATE_PROPERTY.to_string() => "ActivePreReboot".to_string(),
            ACTIVE_OEM_SLOT_PROPERTY.to_string() => "b".to_string(),
            CURRENT_OEM_SLOT_PROPERTY.to_string() => "a".to_string(),
        }));
        let mut mock_metadata_writer = MockMetadataWriter::new();
        mock_metadata_writer
            .expect_write_active_slot()
            .with(eq(Slot::B))
            .times(1)
            .returning(|_| Ok(()));
        mock_metadata_writer
            .expect_write_update_state()
            .with(eq(UpdateState::Ready), eq(UPDATE_STATE_PATH))
            .times(1)
            .returning(|_, _| Ok(()));
        let oem_updater = OemUpdaterImpl::new(
            Some(system_properties.clone()),
            Some(Arc::new(mock_metadata_writer)),
        )
        .unwrap();

        let result = oem_updater.rollback();

        assert!(result.is_ok(), "rollback failed: {:?}", result.err());
        assert_eq!(system_properties.get_property(ACTIVE_OEM_SLOT_PROPERTY).unwrap(), "a");
        assert_eq!(system_properties.get_property(OEM_UPDATE_STATE_PROPERTY).unwrap(), "Ready");
    }

    #[test]
    fn test_rollback_from_active_pre_reboot_no_swap() {
        let system_properties = Arc::new(InMemorySystemProperties::new(hashmap! {
            OEM_OLD_BOOT_ID_PROPERTY.to_string() => get_test_boot_id(),
            OEM_UPDATE_STATE_PROPERTY.to_string() => "ActivePreReboot".to_string(),
            ACTIVE_OEM_SLOT_PROPERTY.to_string() => "b".to_string(),
            CURRENT_OEM_SLOT_PROPERTY.to_string() => "b".to_string(),
        }));
        let mut mock_metadata_writer = MockMetadataWriter::new();
        mock_metadata_writer
            .expect_write_active_slot()
            .with(eq(Slot::B))
            .times(1)
            .returning(|_| Ok(()));
        mock_metadata_writer
            .expect_write_update_state()
            .with(eq(UpdateState::Ready), eq(UPDATE_STATE_PATH))
            .times(1)
            .returning(|_, _| Ok(()));
        let oem_updater = OemUpdaterImpl::new(
            Some(system_properties.clone()),
            Some(Arc::new(mock_metadata_writer)),
        )
        .unwrap();

        let result = oem_updater.rollback();

        assert!(result.is_ok(), "rollback failed: {:?}", result.err());
        assert_eq!(system_properties.get_property(ACTIVE_OEM_SLOT_PROPERTY).unwrap(), "b");
        assert_eq!(system_properties.get_property(OEM_UPDATE_STATE_PROPERTY).unwrap(), "Ready");
    }

    #[test]
    fn test_get_current_state() {
        let sys_props_ready = Arc::new(InMemorySystemProperties::new(hashmap! {
            OEM_OLD_BOOT_ID_PROPERTY.to_string() => get_test_boot_id(),
            ACTIVE_OEM_SLOT_PROPERTY.to_string() => "a".to_string(),
        }));
        let mut mock_mw_ready = MockMetadataWriter::new();
        mock_mw_ready.expect_write_active_slot().returning(|_| Ok(()));
        let updater_ready =
            OemUpdaterImpl::new(Some(sys_props_ready.clone()), Some(Arc::new(mock_mw_ready)))
                .unwrap();
        assert_eq!(updater_ready.get_current_state().unwrap(), UpdateState::Ready);
        assert_eq!(sys_props_ready.get_property(OEM_UPDATE_STATE_PROPERTY).unwrap(), "Ready");
    }

    #[test]
    fn test_did_system_reboot_property_not_defined() {
        let current_boot_id = get_test_boot_id();
        let system_properties = Arc::new(InMemorySystemProperties::new(hashmap! {
            ACTIVE_OEM_SLOT_PROPERTY.to_string() => "a".to_string(),
        }));
        let mut mock_metadata_writer = MockMetadataWriter::new();
        mock_metadata_writer.expect_write_active_slot().with(eq(Slot::A)).returning(|_| Ok(()));
        let result = OemUpdaterImpl::new(
            Some(system_properties.clone()),
            Some(Arc::new(mock_metadata_writer)),
        );
        assert!(result.is_ok(), "OemUpdaterImpl::new failed: {:?}", result.err());
        assert_eq!(
            system_properties.get_property(OEM_OLD_BOOT_ID_PROPERTY).unwrap(),
            current_boot_id
        );
        assert_eq!(system_properties.get_property(OEM_UPDATE_STATE_PROPERTY).unwrap(), "Ready");
    }

    #[test]
    fn test_did_system_reboot_property_read_error() {
        let mut mock_system_properties = MockTestSystemProperties::new();
        let mock_metadata_writer = Arc::new(MockMetadataWriter::new());
        mock_system_properties.expect_read().with(eq(OEM_OLD_BOOT_ID_PROPERTY)).times(1).returning(
            move |_| {
                Err(OemUpdaterError::PropertyReadError {
                    property_name: OEM_OLD_BOOT_ID_PROPERTY.to_string(),
                    source: Box::new(std::io::Error::other("simulated error")),
                })
            },
        );
        let result =
            OemUpdaterImpl::new(Some(Arc::new(mock_system_properties)), Some(mock_metadata_writer));
        match result {
            Err(OemUpdaterError::PropertyReadError { property_name, .. }) => {
                assert_eq!(property_name, OEM_OLD_BOOT_ID_PROPERTY)
            }
            Err(e) => panic!("Expected a PropertyReadError, got {e:?}"),
            Ok(_) => panic!("OemUpdaterImpl::new succeeded unexpectedly"),
        }
    }

    #[test]
    fn test_did_system_reboot_no_reboot() {
        let current_boot_id = get_test_boot_id();
        let system_properties = Arc::new(InMemorySystemProperties::new(hashmap! {
            OEM_OLD_BOOT_ID_PROPERTY.to_string( )=> current_boot_id.clone(),
            ACTIVE_OEM_SLOT_PROPERTY.to_string( )=> "a".to_string(),
        }));
        let mut mock_metadata_writer = MockMetadataWriter::new();
        mock_metadata_writer.expect_write_active_slot().with(eq(Slot::A)).returning(|_| Ok(()));
        let result = OemUpdaterImpl::new(
            Some(system_properties.clone()),
            Some(Arc::new(mock_metadata_writer)),
        );
        assert!(result.is_ok(), "OemUpdaterImpl::new failed: {:?}", result.err());
        assert_eq!(
            system_properties.get_property(OEM_OLD_BOOT_ID_PROPERTY).unwrap(),
            current_boot_id
        );
        assert_eq!(system_properties.get_property(OEM_UPDATE_STATE_PROPERTY).unwrap(), "Ready");
    }

    #[test]
    fn test_get_active_slot_invalid() {
        let system_properties_arc = Arc::new(InMemorySystemProperties::new(hashmap! {
            OEM_OLD_BOOT_ID_PROPERTY.to_string() => get_test_boot_id(),
            OEM_UPDATE_STATE_PROPERTY.to_string() => "Ready".to_string(),
            ACTIVE_OEM_SLOT_PROPERTY.to_string() => "a".to_string(),
        }));
        let mut mock_metadata_writer = MockMetadataWriter::new();
        mock_metadata_writer.expect_write_active_slot().with(eq(Slot::A)).returning(|_| Ok(()));
        let oem_updater = OemUpdaterImpl::new(
            Some(system_properties_arc.clone()),
            Some(Arc::new(mock_metadata_writer)),
        )
        .unwrap();
        system_properties_arc.set_property(ACTIVE_OEM_SLOT_PROPERTY, "c");
        let result = oem_updater.get_active_slot();
        assert!(result.is_err());
        match result.unwrap_err() {
            OemUpdaterError::InvalidSlotError { slot_name } => assert_eq!(slot_name, "c"),
            e => panic!("Expected an InvalidSlotError, got {e:?}"),
        }
    }

    #[test]
    fn test_oem_system_properties_read_success() {
        super::system_properties::set_read_should_fail(false);
        super::system_properties::set_read_should_return_none(false);
        let props = OemSystemProperties;
        let result = props.read("any.property");
        assert!(result.is_ok(), "read failed: {:?}", result.err());
        assert_eq!(result.unwrap(), "dummy_value");
    }

    #[test]
    fn test_oem_system_properties_read_none_returns_not_defined() {
        super::system_properties::set_read_should_fail(false);
        super::system_properties::set_read_should_return_none(true);
        let props = OemSystemProperties;

        let result = props.read("any.property");
        super::system_properties::set_read_should_return_none(false);

        match result {
            Err(OemUpdaterError::PropertyNotDefined { property_name }) => {
                assert_eq!(property_name, "any.property")
            }
            Err(e) => panic!("Expected PropertyNotDefined, got {e:?}"),
            Ok(_) => panic!("OemSystemProperties::read succeeded unexpectedly"),
        }
    }

    #[test]
    fn test_oem_system_properties_write_success() {
        super::system_properties::set_write_should_fail(false);
        let props = OemSystemProperties;

        let result = props.write("any.property", "any.value");
        assert!(result.is_ok(), "write failed: {:?}", result.err());
    }

    #[test]
    fn test_oem_system_properties_write_error() {
        super::system_properties::set_write_should_fail(true);
        let props = OemSystemProperties;

        let result = props.write("any.property", "any.value");
        super::system_properties::set_write_should_fail(false);

        match result {
            Err(OemUpdaterError::PropertyWriteError { property_name, value, .. }) => {
                assert_eq!(property_name, "any.property");
                assert_eq!(value, "any.value");
            }
            Err(e) => panic!("Expected PropertyWriteError, got {e:?}"),
            Ok(_) => panic!("OemSystemProperties::write succeeded unexpectedly"),
        }
    }

    #[test]
    fn test_metadata_writer_impl_write_update_state_success() {
        let temp_dir = tempfile::tempdir().unwrap();
        let file_path = temp_dir.path().join("update_state.txt");
        let writer = MetadataWriterImpl;

        let result = writer.write_update_state(UpdateState::Ready, file_path.to_str().unwrap());
        assert!(result.is_ok(), "write_update_state failed: {:?}", result.err());

        let content = fs::read_to_string(file_path).unwrap();
        assert_eq!(content, "Ready");
    }

    #[test]
    fn test_metadata_writer_impl_write_update_state_open_error() {
        let temp_dir = tempfile::tempdir().unwrap();
        let writer = MetadataWriterImpl;
        let dir_path_str = temp_dir.path().to_str().unwrap();

        let result = writer.write_update_state(UpdateState::Ready, dir_path_str);

        match result {
            Err(OemUpdaterError::IoError { path_name, .. }) => assert_eq!(path_name, dir_path_str),
            Err(e) => panic!("Expected IoError for path '{dir_path_str}', but got {e:?}"),
            Ok(_) => panic!("MetadataWriterImpl::write_update_state succeeded unexpectedly"),
        }
    }
}
