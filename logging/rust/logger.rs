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

//! # Logger supporting methods

mod utils;

use log::{error, trace, LevelFilter};
use sdv_status_rs::{SdvResult, SdvStatus, SdvStatusCode};
use std::result::Result::{Err, Ok};

/// Initialize default logger with the provided name of the component.
///
/// # Arguments
/// * `component_name` - A string slice with the Core component name to be printed by logger.
///   The string cannot be empty, and it allows only alphanumeric characters and the special characters: '.', '-', '_', '@' or ':'.
///   It cannot contain two consecutive dots "..", nor start or end with a dot '.'.
///
/// # Examples
/// ```
/// let result = init_logger("service_discovery");
/// ```
pub fn init_logger(component_name: &str) -> SdvResult<()> {
    if !utils::is_valid_name(component_name) {
        let status = SdvStatus::with_message(
            SdvStatusCode::InvalidArgument,
            format!("Invalid tag: '{component_name}'"),
        );
        eprintln!("ERROR: {status:?}");
        return Err(status);
    }

    let is_logger_initialized = logger::init(
        logger::Config::default()
            .with_tag_on_device(component_name)
            // Pass all logs down to Android's liblog.
            // It will consider the log level applied via system properties.
            .with_max_level(LevelFilter::Trace),
    );
    if !is_logger_initialized {
        let status =
            SdvStatus::with_message(SdvStatusCode::AlreadyExists, "Logger already initialized");
        eprintln!("ERROR: {status:?}");
        return Err(status);
    }

    redirect_panics_to_logcat();
    trace!("Default logger is initialized.");
    Ok(())
}

/// Initializes default logger with invalid characters in the tag converted.
///
/// # Arguments
/// * `tag` - A string slice to be sanitized into a logger-friendly string and printed by logger.
///   Any invalid character (not alphanumeric characters and not among {'-', '_', '@', ':'}) will be converted into underscore '_'.
///
/// # Examples
/// ```
/// // The tag will be converted into `com_package_name_ServiceBundleName_instance_name`
/// let result = init_logger_permissive("com.package.name.ServiceBundleName/instance_name");
/// ```
pub fn init_logger_permissive(tag: &str) -> SdvResult<()> {
    let valid_component_name =
        tag.replace(|c: char| !c.is_alphanumeric() && !"_-@:".contains(c), "_");
    init_logger(&valid_component_name)
}

/// Redirect panic messages to logcat as error
fn redirect_panics_to_logcat() {
    std::panic::set_hook(Box::new(|panic_info| {
        error!("{panic_info}");
    }));
    trace!("Panics are redirected to logger errors.");
}

#[test]
fn initialization_fails_when_called_twice() {
    // GIVEN some component to use logger
    let component_name = "update_manager";
    // WHEN the 1st time logger is initialized
    let result = init_logger(component_name);
    // THEN no errors
    assert!(result.is_ok());
    // WHEN the 2d time logger is initialized
    let result = init_logger(component_name);
    // THEN an AlreadyExists error status is returned
    assert!(result.is_err());
    assert_eq!(result.err().unwrap().status_code(), SdvStatusCode::AlreadyExists);
}

#[test]
fn initialization_fails_when_called_with_invalid_component_name() {
    // GIVEN an invalid component name
    let invalid_component = ".invalid component.";
    // WHEN try to initialize
    let result = init_logger(invalid_component);
    // THEN an InvalidArgument error status is returned
    assert!(result.is_err());
    assert_eq!(result.err().unwrap().status_code(), SdvStatusCode::InvalidArgument);
}

#[test]
fn init_logger_permissive_succeeds() {
    let tag_with_invalid_chars = "package.Service!@#$%^&*()Bundle/instance";

    let result = init_logger_permissive(tag_with_invalid_chars);

    assert!(result.is_ok());
}

#[test]
fn init_logger_permissive_succeeds_with_unicode() {
    let tag_with_unicode_chars = "\u{2603}";

    let result = init_logger_permissive(tag_with_unicode_chars);

    assert!(result.is_ok());
}

#[test]
fn init_logger_permissive_fails_when_called_twice() {
    let tag_with_valid_chars = "package_Service@:Bundle-instance";

    let result = init_logger_permissive(tag_with_valid_chars);
    assert!(result.is_ok());

    let result = init_logger_permissive(tag_with_valid_chars);
    assert!(result.is_err());
    assert_eq!(result.err().unwrap().status_code(), SdvStatusCode::AlreadyExists);
}
