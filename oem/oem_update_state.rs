// Copyright 2024 Google LLC

//! Defines the oem update state.

use crate::oem_updater_error::OemUpdaterError;
use crate::{OemSystemProperties, SystemProperties};

use log::{error, warn};
use std::convert::{From, TryFrom};

const OEM_UPDATE_STATE_PROPERTY: &str = "persist.sdv.oem_update_state";

/// TODO(b/378423974): Remove once all variants are used.
#[allow(dead_code)]
#[derive(Debug, PartialEq, Clone)]
pub enum UpdateState {
    /// OemUpdater is ready for an update request.
    Ready,
    /// OemUpdater is switching the active slot.
    Active,
    /// OemUpdater has prepared a writable slot for updates.
    Prepare,
    /// OemUpdater has switched the active slot and is awaiting a reboot.
    ActivePreReboot,
    /// OemUpdater has rebooted and is awaiting a commit or rollback signal.
    ActivePostReboot,
    /// OemUpdater has received a commit signal.
    Commit,
    /// OemUpdater has received a rollback signal.
    RollbackReboot,
    /// OemUpdater has received a rollback signal.
    Rollback,
}

impl TryFrom<&str> for UpdateState {
    type Error = OemUpdaterError;

    fn try_from(update_state: &str) -> Result<Self, Self::Error> {
        match update_state {
            "Ready" => Ok(UpdateState::Ready),
            "Active" => Ok(UpdateState::Active),
            "Prepare" => Ok(UpdateState::Prepare),
            "ActivePreReboot" => Ok(UpdateState::ActivePreReboot),
            "ActivePostReboot" => Ok(UpdateState::ActivePostReboot),
            "Commit" => Ok(UpdateState::Commit),
            "RollbackReboot" => Ok(UpdateState::RollbackReboot),
            "Rollback" => Ok(UpdateState::Rollback),
            _ => Err(OemUpdaterError::InvalidUpdateStateError {
                update_state: update_state.to_string(),
            }),
        }
    }
}

impl From<UpdateState> for &'static str {
    fn from(val: UpdateState) -> Self {
        match val {
            UpdateState::Ready => "Ready",
            UpdateState::Active => "Active",
            UpdateState::Prepare => "Prepare",
            UpdateState::ActivePreReboot => "ActivePreReboot",
            UpdateState::ActivePostReboot => "ActivePostReboot",
            UpdateState::Commit => "Commit",
            UpdateState::RollbackReboot => "RollbackReboot",
            UpdateState::Rollback => "Rollback",
        }
    }
}

impl UpdateState {
    /// Validates that the next update state is permitted.
    pub fn validate_transition(&self, next_state: UpdateState) -> Result<(), OemUpdaterError> {
        if matches!(
            (self, next_state.clone()),
            (UpdateState::Ready, UpdateState::Prepare)
                | (UpdateState::Prepare, UpdateState::Active)
                | (UpdateState::Prepare, UpdateState::Rollback)
                | (UpdateState::Active, UpdateState::ActivePreReboot)
                | (UpdateState::Active, UpdateState::Rollback)
                | (UpdateState::ActivePreReboot, UpdateState::ActivePostReboot)
                | (UpdateState::ActivePreReboot, UpdateState::Rollback)
                | (UpdateState::ActivePostReboot, UpdateState::Commit)
                | (UpdateState::ActivePostReboot, UpdateState::RollbackReboot)
                | (UpdateState::RollbackReboot, UpdateState::Ready)
                | (UpdateState::Commit, UpdateState::Ready)
                | (UpdateState::Rollback, UpdateState::Ready)
        ) {
            Ok(())
        } else {
            Err(OemUpdaterError::InvalidRequestError {
                reason: format!("Invalid transition from {:?} to {:?}", self, next_state),
            })
        }
    }
}

/// Manages the current update state.
pub struct UpdateStatus {
    system_properties: Box<dyn SystemProperties>,
}

impl UpdateStatus {
    /// UpdateStatus constructor
    pub fn new(system_properties: Option<Box<dyn SystemProperties>>) -> Self {
        let update_status = UpdateStatus {
            system_properties: system_properties.unwrap_or_else(|| Box::new(OemSystemProperties)),
        };

        match update_status.get_current_state() {
            Err(OemUpdaterError::PropertyNotDefined { property_name }) => {
                warn!(
                    "Failed to read the initial current state since property '{}' is not defined",
                    property_name
                );
                if let Err(e) = update_status
                    .system_properties
                    .write(OEM_UPDATE_STATE_PROPERTY, UpdateState::Ready.into())
                {
                    error!("Failed to set initial current state to Ready: {:?}", e);
                }
            }
            Err(e) => error!("Failed to read the initial current state: {:?}", e),
            _ => (),
        };

        update_status
    }

    /// UpdateStatus constructor with initial state
    pub fn new_with_state(initial_state: UpdateState) -> Self {
        let update_status = UpdateStatus { system_properties: Box::new(OemSystemProperties) };

        if let Err(e) = update_status
            .system_properties
            .write(OEM_UPDATE_STATE_PROPERTY, initial_state.clone().into())
        {
            error!("Failed to set initial current state to {:?} : {:?}", initial_state, e);
        }

        update_status
    }

    /// Updates the current update state.
    pub fn update(&mut self, new_state: UpdateState) -> Result<(), OemUpdaterError> {
        let current_state = self.get_current_state()?;

        current_state.validate_transition(new_state.clone())?;

        self.system_properties.write(OEM_UPDATE_STATE_PROPERTY, new_state.into())
    }

    /// Returns the current update state.
    pub fn get_current_state(&self) -> Result<UpdateState, OemUpdaterError> {
        let oem_update_state_property = self.system_properties.read(OEM_UPDATE_STATE_PROPERTY)?;
        UpdateState::try_from(oem_update_state_property.as_str())
    }
}
