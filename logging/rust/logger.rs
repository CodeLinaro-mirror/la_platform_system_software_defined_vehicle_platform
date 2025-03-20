// Copyright 2023 Google LLC

//! # Logger supporting methods

mod utils;

use log::{error, trace, Level};
use sdv_status_rs::{SdvResult, SdvStatus, SdvStatusCode};
use std::result::Result::{Err, Ok};

/// Convert a log level into matching C++ android_LogPriority.
fn android_log_priority_from_level(level: Level) -> i32 {
    match level {
        Level::Trace => 2,
        Level::Debug => 3,
        Level::Info => 4,
        Level::Warn => 5,
        Level::Error => 6,
    }
}

// TODO(b/274754131): this should be defined in android_log-sys crate instead.
extern "C" {
    fn __android_log_set_minimum_priority(priority: i32) -> i32;
}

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

    // TODO(b/274755565): add command line argument for the log level configuration
    let min_level = Level::Trace;
    let is_logger_initialized = logger::init(
        logger::Config::default()
            .with_tag_on_device(component_name)
            .with_max_level(min_level.to_level_filter()),
    );
    if !is_logger_initialized {
        let status =
            SdvStatus::with_message(SdvStatusCode::AlreadyExists, "Logger already initialized");
        eprintln!("ERROR: {status:?}");
        return Err(status);
    }
    // TODO(b/274755164): this would fit better in android_logger crate, so that
    // setting log level through Config also applies to C++ logs
    // SAFETY: This call is safe for all argument values.
    unsafe {
        __android_log_set_minimum_priority(android_log_priority_from_level(min_level));
    }
    redirect_panics_to_logcat();
    trace!("Default logger is initialized.");
    Ok(())
}

/// Redirect panic messages to logcat as error
fn redirect_panics_to_logcat() {
    std::panic::set_hook(Box::new(|panic_info| {
        error!("{}", panic_info);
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
