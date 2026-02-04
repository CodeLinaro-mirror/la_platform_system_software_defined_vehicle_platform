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

//! Defines Oem Partition Updater Test utils.

use sdv_oem_updater_impl::oem_updater_error::OemUpdaterError;
use sdv_oem_updater_impl::SystemProperties;
use std::collections::HashMap;
use std::sync::Arc;
use std::sync::Mutex;

/// Provides test fake for SystemProperties.
#[derive(Clone, Default)]
pub struct FakeSystemProperties {
    properties: Arc<Mutex<HashMap<String, String>>>,
}

impl FakeSystemProperties {
    /// FakeSystemProperties constructor
    pub fn new() -> Self {
        FakeSystemProperties { properties: Arc::new(Mutex::new(HashMap::new())) }
    }
}

impl SystemProperties for FakeSystemProperties {
    fn read(&self, property_name: &str) -> Result<String, OemUpdaterError> {
        let properties = self.properties.lock().unwrap();
        match properties.get(property_name) {
            Some(value) => Ok(value.to_string()),
            None => Err(OemUpdaterError::PropertyNotDefined {
                property_name: property_name.to_string(),
            }),
        }
    }

    fn write(&self, property_name: &str, value: &str) -> Result<(), OemUpdaterError> {
        let mut properties = self.properties.lock().unwrap();
        properties.insert(property_name.to_string(), value.to_string());

        Ok(())
    }
}
