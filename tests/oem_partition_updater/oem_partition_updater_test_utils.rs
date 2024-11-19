// Copyright 2024 Google LLC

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
