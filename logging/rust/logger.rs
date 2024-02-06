// Copyright 2023 Google LLC

//! # Logger supporting methods

mod utils;

use log::{error, trace, Level};
use std::result::Result;
use std::result::Result::{Err, Ok};
use thiserror::Error;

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

/// Logger errors
#[derive(Debug, Error, Eq, PartialEq)]
pub enum LoggerError {
    /// Logger error when initialization failed because logger for that component is already initialized.
    #[error("Logger for '{0}' already initialized")]
    AlreadyInitializedError(String),
    /// Logger error when wrong tag for component name is provided for initializing the logger
    #[error("Wrong tag for component name '{0}'")]
    WrongTagError(String),
}

/// Initialize default logger with the provided name of the component.
///
/// # Arguments
/// * `component_name` - A string slice with the Core component name to be printed by logger.
/// The string cannot be empty, and it allows only alphanumeric characters and the special characters: '.', '-', '_', '@' or ':'.
/// It cannot contain two consecutive dots "..", nor start or end with a dot '.'.
///
/// # Examples
/// ```
/// let result = init_logger("service_discovery");
/// ```
pub fn init_logger(component_name: &str) -> Result<(), LoggerError> {
    if !utils::is_valid_name(component_name) {
        let error = LoggerError::WrongTagError(String::from(component_name));
        eprintln!("ERROR: {error}.");
        return Err(error);
    }
    // TODO(b/274755565): add command line argument for the log level configuration
    let min_level = Level::Trace;
    let is_logger_initialized = logger::init(
        logger::Config::default()
            .with_tag_on_device(component_name)
            .with_max_level(min_level.to_level_filter()),
    );
    if !is_logger_initialized {
        let error = LoggerError::AlreadyInitializedError(String::from(component_name));
        eprintln!("ERROR: {error}.");
        return Err(error);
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
    assert_eq!(
        // WHEN the 1st time logger is initialized
        init_logger(component_name),
        // THEN no errors
        Ok(())
    );
    assert_eq!(
        // WHEN the 2d time logger is initialized
        init_logger(component_name),
        // THEN LoggerError::InitializationError is returned
        Err(LoggerError::AlreadyInitializedError(String::from(component_name)))
    );
}

#[test]
fn initialization_fails_when_called_with_invalid_component_name() {
    // GIVEN an invalid component name
    let invalid_component = ".invalid component.";
    assert_eq!(
        // WHEN try to initialize
        init_logger(invalid_component),
        // THEN LoggerError::WrongTagError is returned
        Err(LoggerError::WrongTagError(String::from(invalid_component)))
    );
}
