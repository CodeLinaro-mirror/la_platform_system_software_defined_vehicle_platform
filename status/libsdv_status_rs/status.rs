// Copyright 2024 Google LLC

//! SDV error Rust APIs

use sdv_status_sys as sys;
use std::fmt::{self, Debug, Display};

use crate::status_code::SdvStatusCode;

/// SDV error type.
#[derive(thiserror::Error)]
pub struct SdvStatus {
    code: SdvStatusCode,
    message: Option<String>,
}

impl SdvStatus {
    /// Creates a new `SdvStatus` without an error message.
    pub fn new(code: SdvStatusCode) -> Self {
        Self { code, message: None }
    }

    /// Creates a new SdvStatus with a human readable error message from the provided raw `sdv_status_t`.
    pub fn with_message(code: SdvStatusCode, message: impl Into<String>) -> Self {
        Self { code, message: Some(message.into()) }
    }

    /// Creates a new `SdvStatus` without an error message from the provided raw `sdv_status_t`.
    pub fn from_raw_code(code: sys::sdv_status_t) -> SdvStatus {
        Self::new(code.into())
    }

    /// Creates a new SdvStatus with a human readable error message.
    pub fn from_raw_code_with_message(
        code: sys::sdv_status_t,
        message: impl Into<String>,
    ) -> SdvStatus {
        Self::with_message(code.into(), message.into())
    }

    /// Checks if the status is OK.
    pub fn is_ok(&self) -> bool {
        self.status_code() == SdvStatusCode::Ok
    }

    /// Gets the status code.
    pub fn status_code(&self) -> SdvStatusCode {
        self.code
    }
}

impl Display for SdvStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?}", self.status_code())
    }
}

impl Debug for SdvStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let Some(message) = &self.message {
            write!(f, "{:?}: {}", self.status_code(), message)
        } else {
            write!(f, "{:?}", self.status_code())
        }
    }
}

/// Conversion from SdvResult<()> to SdvStatus.
impl From<SdvResult<()>> for SdvStatus {
    fn from(result: SdvResult<()>) -> SdvStatus {
        match result {
            Ok(_) => SdvStatus::new(SdvStatusCode::Ok),
            Err(e) => e,
        }
    }
}

/// SDV result type.
pub type SdvResult<T> = std::result::Result<T, SdvStatus>;

/// Conversion from SdvStatus to SdvResult<()> .
impl From<SdvStatus> for SdvResult<()> {
    fn from(status: SdvStatus) -> SdvResult<()> {
        if status.is_ok() {
            Ok(())
        } else {
            Err(status)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn create_status_without_error_message() {
        let status = SdvStatus::new(SdvStatusCode::AlreadyExists);
        assert_eq!(SdvStatusCode::AlreadyExists, status.status_code());
        eprintln!("{:?}", status);
    }

    #[test]
    fn create_status_with_error_message() {
        let status =
            SdvStatus::with_message(SdvStatusCode::AlreadyExists, "Service already registered");
        assert_eq!(SdvStatusCode::AlreadyExists, status.status_code());
    }

    #[test]
    fn test_display_trait() {
        let status =
            SdvStatus::with_message(SdvStatusCode::AlreadyExists, "Service already registered");
        assert_eq!(format!("{}", status), "AlreadyExists");
    }

    #[test]
    fn test_debug_trait() {
        // ASCII encoded error message.
        let status =
            SdvStatus::with_message(SdvStatusCode::AlreadyExists, "Service Foo already registered");
        assert_eq!(format!("{:?}", status), "AlreadyExists: Service Foo already registered");

        // UTF-8 encoded error message.
        let status =
            SdvStatus::with_message(SdvStatusCode::AlreadyExists, "❌ Service Foo déjà enregistré");
        assert_eq!(format!("{:?}", status), "AlreadyExists: ❌ Service Foo déjà enregistré");
    }

    #[test]
    fn convert_result_to_status() {
        let result: SdvResult<()> = Ok(());
        assert!(SdvStatus::from(result).is_ok());

        let result: SdvResult<()> = Err(SdvStatus::new(SdvStatusCode::Unavailable));
        assert_eq!(SdvStatusCode::Unavailable, SdvStatus::from(result).status_code());
    }

    #[test]
    fn convert_status_to_result() {
        let status = SdvStatus::new(SdvStatusCode::Ok);
        let result: SdvResult<()> = status.into();
        assert!(result.is_ok());

        let status = SdvStatus::new(SdvStatusCode::Unavailable);
        let result: SdvResult<()> = status.into();
        assert!(result.is_err());
    }
}
