// Copyright 2024 Google LLC

//! Defines the oem updater implementation.

pub mod oem_update_state;
pub mod oem_updater_error;

use crate::oem_update_state::{UpdateState, UpdateStatus};
use crate::oem_updater_error::OemUpdaterError;

use log::{error, info};
use mockall::automock;
use rustutils::system_properties;
use std::convert::{Into, TryFrom};
use std::fmt;
use std::fs::{read_to_string, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Duration;

const OEM_UPDATE_PATH: &str = "/oem_updates";
const ACTIVE_SLOT_FILE_PATH: &str = "/oem_metadata/active_slot";
const UPDATE_STATE_PATH: &str = "/oem_metadata/update_state";
const ACTIVE_OEM_SLOT_PROPERTY: &str = "persist.sdv.active_oem_slot";
// TODO(b/379199763): Determine if this read-only property can be set by the bootloader instead.
const CURRENT_OEM_SLOT_PROPERTY: &str = "ro.boot.sdv.current_oem_slot";
const OEM_OLD_BOOT_ID_PROPERTY: &str = "persist.sdv.oem_old_boot_id";
const PROC_FS_BOOT_ID_PATH: &str = "/proc/sys/kernel/random/boot_id";
const MOUNT_TIMEOUT: Duration = Duration::from_secs(5);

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

        let target_path = Path::new(OEM_UPDATE_PATH);

        // After the update state has been updated to Prepare, the /oem_updates directory will be mounted.
        Self::wait_for_mount(target_path, MOUNT_TIMEOUT)?;

        self.metadata_writer.write_update_state(UpdateState::Prepare, UPDATE_STATE_PATH)?;
        Ok(target_path.to_path_buf())
    }

    /// Activate an oem partition update.
    pub fn activate(&self) -> Result<(), OemUpdaterError> {
        let mut update_status = self.update_status.lock().unwrap();
        update_status.update(UpdateState::Active)?;

        if let Err(err) = self.get_current_slot() {
            error!("Error getting current slot: {}", err);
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
                    "The old boot id is not set, setting {:?} to {:?}",
                    OEM_OLD_BOOT_ID_PROPERTY, boot_id
                );
                system_properties.write(OEM_OLD_BOOT_ID_PROPERTY, boot_id.as_str())?;
                return Ok(true);
            }
            Err(e) => return Err(e),
        };

        if boot_id != old_boot_id {
            info!("Setting old boot id to current boot id: {:?}", boot_id);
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
            error!("Failed to read: {} due to {}", property_name, e);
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
            error!("Failed to write {} to {} due to {}", value, property_name, e);
            OemUpdaterError::PropertyWriteError {
                property_name: property_name.to_string(),
                value: value.to_string(),
                source: Box::new(e),
            }
        })
    }
}

/// Wrapper used to write metadata disk.
#[automock]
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

        write!(file, "{}", update_state_str).map_err(|e| OemUpdaterError::IoError {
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

        write!(file, "{}", active_slot).map_err(|e| OemUpdaterError::IoError {
            path_name: ACTIVE_SLOT_FILE_PATH.to_string(),
            source: Box::new(e),
        })?;

        Ok(())
    }
}
