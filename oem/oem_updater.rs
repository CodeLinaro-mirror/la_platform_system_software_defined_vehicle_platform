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

//! Defines the oem updater interface.

use once_cell::sync::OnceCell;
use sdv_oem_updater_impl::oem_update_state::UpdateState;
use sdv_oem_updater_impl::oem_updater_error::OemUpdaterError;
use sdv_oem_updater_impl::{OemUpdaterImpl, Slot};
use std::path::PathBuf;

static INSTANCE: OnceCell<OemUpdater> = OnceCell::new();

/// OemUpdater
pub struct OemUpdater {
    oem_updater_impl: OemUpdaterImpl,
}

impl OemUpdater {
    /// OemUpdater constructor
    pub fn get_instance() -> Result<&'static Self, OemUpdaterError> {
        INSTANCE.get_or_try_init(|| {
            OemUpdaterImpl::new(None, None).map(|oem_updater_impl| OemUpdater { oem_updater_impl })
        })
    }

    /// Prepare for an /oem_ab partition update.
    pub fn prepare(&self) -> Result<PathBuf, OemUpdaterError> {
        self.oem_updater_impl.prepare()
    }

    /// Activate an /oem_ab partition update.
    pub fn activate(&self) -> Result<(), OemUpdaterError> {
        self.oem_updater_impl.activate()
    }

    /// Commit an /oem_ab partition update after verification.
    pub fn commit(&self) -> Result<(), OemUpdaterError> {
        self.oem_updater_impl.commit()
    }

    /// Rollback the previous /oem_ab partition update.
    pub fn rollback(&self) -> Result<(), OemUpdaterError> {
        self.oem_updater_impl.rollback()
    }

    /// Return the active /oem_ab partition slot.
    pub fn get_active_slot(&self) -> Result<Slot, OemUpdaterError> {
        self.oem_updater_impl.get_active_slot()
    }

    /// Return the current /oem_ab partition slot.
    pub fn get_current_slot(&self) -> Result<Slot, OemUpdaterError> {
        self.oem_updater_impl.get_current_slot()
    }

    /// Return the current update status.
    pub fn get_current_state(&self) -> Result<UpdateState, OemUpdaterError> {
        self.oem_updater_impl.get_current_state()
    }
}
