// Copyright 2024 Google LLC

//! Defines the oem updater implementation.

pub mod oem_update_state;
pub mod oem_updater_error;

use crate::oem_update_state::{UpdateState, UpdateStatus};
use crate::oem_updater_error::OemUpdaterError;

use log::{error, info};
use mockall::automock;
use nix::mount::{mount, umount2, MntFlags, MsFlags};
use rustutils::system_properties;
use std::convert::{Into, TryFrom};
use std::fmt;
use std::fs::OpenOptions;
use std::io::Read;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

const OEM_UPDATE_PATH: &str = "/oem_updates";
const ACTIVE_OEM_SLOT_PROPERTY: &str = "persist.sdv.active_oem_slot";
// TODO(b/379199763): Determine if this read-only property can be set by the bootloader instead.
const CURRENT_OEM_SLOT_PROPERTY: &str = "ro.boot.sdv.current_oem_slot";
const METADATA_FILE_PATH: &str = "/oem_updates/metadata";

/// Oem Updater Implementation
pub struct OemUpdaterImpl {
    system_properties: Arc<dyn SystemProperties>,
    mounter: Box<dyn LibcMounter>,
    update_status: Mutex<UpdateStatus>,
}

impl OemUpdaterImpl {
    /// OemUpdaterImpl constructor
    pub fn new(
        system_properties: Option<Arc<dyn SystemProperties>>,
        mounter: Option<Box<dyn LibcMounter>>,
    ) -> Result<Self, OemUpdaterError> {
        let system_properties = system_properties.unwrap_or_else(|| Arc::new(OemSystemProperties));

        // Ensure that the current update status is initialized correctly. Otherwise, notify the caller that the OemUpdaterImpl failed to initialize.
        let update_status = UpdateStatus::new(Some(system_properties.clone()))
            .map_err(|e| OemUpdaterError::InitializationError(Box::new(e)))?;

        Ok(Self {
            system_properties,
            mounter: mounter.unwrap_or_else(|| Box::new(LibcMounterImpl)),
            update_status: update_status.into(),
        })
    }

    /// Prepare for an oem partition update.
    /// Return a writable path that can be updated.
    pub fn prepare(&self) -> Result<PathBuf, OemUpdaterError> {
        let mut update_status = self.update_status.lock().unwrap();
        update_status.update(UpdateState::Prepare)?;

        let writable_slot = self.get_current_slot()?.get_other_slot();
        let source_path_str = self.get_block_device_path(writable_slot)?;
        let source_path = Path::new(&source_path_str);
        let target_path = Path::new(OEM_UPDATE_PATH);

        let res = self.mounter.mount(
            source_path,
            target_path,
            "f2fs",
            MsFlags::MS_NOATIME | MsFlags::MS_NOSUID | MsFlags::MS_NODEV | MsFlags::MS_NOEXEC,
        );

        match res {
            Ok(_) => Ok(target_path.to_path_buf()),
            Err(e) => Err(OemUpdaterError::MountError {
                error: e,
                source_path: source_path.to_string_lossy().to_string(),
                target_path: target_path.to_string_lossy().to_string(),
            }),
        }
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
            self.write_metadata()?;
        }

        update_status.update(UpdateState::ActivePreReboot)?;

        Ok(())
    }

    /// Commit an oem partition update after verification.
    pub fn commit(&self) -> Result<(), OemUpdaterError> {
        let mut update_status = self.update_status.lock().unwrap();
        update_status.update(UpdateState::Commit)?;
        update_status.update(UpdateState::Ready)?;

        Ok(())
    }

    /// Rollback the previous oem partition update.
    pub fn rollback(&self) -> Result<(), OemUpdaterError> {
        let mut update_status = self.update_status.lock().unwrap();
        let current_state = update_status.get_current_state()?;

        match current_state {
            UpdateState::Prepare => {
                // In the Prepare state, the '/oem_updates' path has been mounted as writable and should be unmounted.
                let path = Path::new(OEM_UPDATE_PATH);
                if let Err(e) = self.mounter.umount2(path) {
                    return Err(OemUpdaterError::UnmountError {
                        error: e,
                        path: path.to_string_lossy().to_string(),
                    });
                }
            }
            UpdateState::Active | UpdateState::ActivePreReboot | UpdateState::ActivePostReboot => {
                // It's possible that the active and current slot are the same, indicating that the active slot failed to be updated.
                let active_slot = self.get_active_slot()?;
                let current_slot = self.get_current_slot()?;

                if active_slot == current_slot {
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
                    return Ok(());
                }
            }
            _ => {}
        }

        update_status.update(UpdateState::Rollback)?;
        update_status.update(UpdateState::Ready)?;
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

    fn get_block_device_path(&self, slot: Slot) -> Result<String, OemUpdaterError> {
        let slot = self
            .system_properties
            .read(&format!("persist.sdv.oem_slot_{}_device", slot.as_str()))?;
        Ok(slot)
    }

    /// Return the current update state.
    pub fn get_current_state(&self) -> Result<UpdateState, OemUpdaterError> {
        let update_status = self.update_status.lock().unwrap();
        update_status.get_current_state()
    }

    fn write_metadata(&self) -> Result<(), OemUpdaterError> {
        let mut file = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(METADATA_FILE_PATH)
            .map_err(|e| OemUpdaterError::IoError {
                path_name: METADATA_FILE_PATH.to_string(),
                source: Box::new(e),
            })?;

        let mut content = String::new();
        file.read_to_string(&mut content).map_err(|e| OemUpdaterError::IoError {
            path_name: METADATA_FILE_PATH.to_string(),
            source: Box::new(e),
        })?;

        let active_slot = self.get_active_slot()?;
        let mut counter: i32 =
            content.trim().parse().unwrap_or(if active_slot == Slot::A { 1 } else { 0 });
        counter += 2;

        // Truncate the file to 0 bytes before overwriting with the new value.
        file.set_len(0).map_err(|e| OemUpdaterError::IoError {
            path_name: METADATA_FILE_PATH.to_string(),
            source: Box::new(e),
        })?;

        write!(file, "{}", counter).map_err(|e| OemUpdaterError::IoError {
            path_name: METADATA_FILE_PATH.to_string(),
            source: Box::new(e),
        })?;

        Ok(())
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

/// Wrapper used to mount a partition.
#[automock]
pub trait LibcMounter: Send + Sync {
    /// Mounts the block device specified on the source path on the target path.
    fn mount(
        &self,
        source: &Path,
        target: &Path,
        fstype: &str,
        flags: MsFlags,
    ) -> Result<(), nix::Error>;

    /// Unmounts the path specified.
    fn umount2(&self, path: &Path) -> Result<(), nix::Error>;
}

struct LibcMounterImpl;

impl LibcMounter for LibcMounterImpl {
    fn mount(
        &self,
        source: &Path,
        target: &Path,
        fstype: &str,
        flags: MsFlags,
    ) -> Result<(), nix::Error> {
        mount(Some(source), target, Some(fstype), flags, Some(""))
    }

    fn umount2(&self, path: &Path) -> Result<(), nix::Error> {
        umount2(path, MntFlags::empty())
    }
}
