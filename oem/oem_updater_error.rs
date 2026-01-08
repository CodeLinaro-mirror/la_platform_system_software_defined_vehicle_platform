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

//! Defines OemUpdater errors.

use std::error::Error;
use thiserror::Error;

/// Errors originating from the OemUpdater
#[derive(Error, Debug)]
pub enum OemUpdaterError {
    /// Invalid OemUpdater request
    #[error("Invalid request: {reason} ")]
    InvalidRequestError {
        /// Invalid request reason
        reason: String,
    },

    /// Mounting error
    #[error("Failed to mount path: {path}")]
    MountError {
        /// Mount path
        path: String,
    },

    /// Invalid Slot
    #[error("Invalid slot name: {slot_name} ")]
    InvalidSlotError {
        /// Invalid slot name
        slot_name: String,
    },

    /// Invalid Update State
    #[error("Invalid update state: {update_state} ")]
    InvalidUpdateStateError {
        /// Invalid update state
        update_state: String,
    },

    /// Error while reading a system property
    #[error("Failed to read system property '{property_name}': {source}")]
    PropertyReadError {
        /// Property name
        property_name: String,
        /// Source error
        #[source]
        source: Box<dyn Error>,
    },

    /// Error while writing a system property
    #[error("Failed to write property '{property_name}' to '{value}': {source}")]
    PropertyWriteError {
        /// Property name
        property_name: String,
        /// Value
        value: String,
        /// Source error
        #[source]
        source: Box<dyn Error>,
    },

    /// Undefined system property
    #[error("System property '{property_name}' not defined")]
    PropertyNotDefined {
        /// Proerty name
        property_name: String,
    },

    /// Error while reading from or writing to a file
    #[error("Failed to read/write from path '{path_name}': {source}")]
    IoError {
        /// File path name
        path_name: String,
        /// Source error
        #[source]
        source: Box<dyn Error>,
    },

    /// Error while attempting to initialize the OemUpdater
    #[error("Failed to initialize OemUpdater")]
    InitializationError(#[from] Box<OemUpdaterError>),
}
