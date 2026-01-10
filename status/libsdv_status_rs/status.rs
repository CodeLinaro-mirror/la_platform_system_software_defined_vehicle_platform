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

//! SDV error Rust APIs

use binder::StatusCode as BinderStatusCode;
use sdv_status_sys as sys;
use std::error::Error;
use std::fmt::{self, Debug, Display};

use crate::status_code::SdvStatusCode;

/// Creates a mapper function for use in `Result::map_err()` that derives a
/// [SdvStatus] from the causal [SdvStatus].
#[macro_export]
macro_rules! derive {
    ($code:expr) => {
        |status| $crate::SdvStatus::with_cause($code, status)
    };
    ($code:expr, $message:expr) => {
        |status| $crate::SdvStatus::with_cause_and_message($code, status, $message)
    };
}

/// SDV error type.
#[derive(Debug, thiserror::Error)]
pub struct SdvStatus {
    code: SdvStatusCode,
    cause: Option<Box<dyn Error + Send + Sync>>,
    message: Option<String>,
}

impl SdvStatus {
    /// Creates a new `SdvStatus` without an error message.
    pub fn new(code: SdvStatusCode) -> Self {
        Self { code, cause: None, message: None }
    }

    /// Creates a new SdvStatus with a human readable error message from the
    /// provided [SdvStatusCode].
    pub fn with_message(code: SdvStatusCode, message: impl Into<String>) -> Self {
        Self { code, cause: None, message: Some(message.into()) }
    }

    /// Creates a new SdvStatus from the provided [SdvStatusCode] and a causal
    /// [Error] error.
    pub fn with_cause(code: SdvStatusCode, cause: impl Error + Send + Sync + 'static) -> Self {
        Self { code, cause: Some(Box::new(cause)), message: None }
    }

    /// Creates a new SdvStatus with a human readable error message from the
    /// provided [SdvStatusCode] and a causal [SdvStatus] error.
    pub fn with_cause_and_message(
        code: SdvStatusCode,
        cause: impl Error + Send + Sync + 'static,
        message: impl Into<String>,
    ) -> Self {
        Self { code, cause: Some(Box::new(cause)), message: Some(message.into()) }
    }

    /// Creates a new `SdvStatus` without an error message from the provided raw
    /// `sdv_status_t`.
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

    /// Returns whether this [SdvStatus] has a causal [SdvStatus] error set.
    pub fn has_cause(&self) -> bool {
        self.cause.is_some()
    }
}

impl Display for SdvStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let Some(message) = &self.message {
            write!(f, "{}: {}", self.status_code(), message)?;
        } else {
            write!(f, "{}", self.status_code())?;
        }

        if let Some(cause) = &self.cause {
            write!(f, " (caused by {cause})")?;
        }

        Ok(())
    }
}

impl From<BinderStatusCode> for SdvStatus {
    #[inline]
    fn from(binder_status_code: BinderStatusCode) -> SdvStatus {
        match binder_status_code {
            BinderStatusCode::OK => SdvStatus::new(SdvStatusCode::Ok),
            _ => {
                let binder_status: binder::Status = binder_status_code.into();
                SdvStatus::from(binder_status)
            }
        }
    }
}

impl From<binder::Status> for SdvStatus {
    #[inline]
    fn from(binder_status: binder::Status) -> SdvStatus {
        if binder_status.is_ok() {
            SdvStatus::new(SdvStatusCode::Ok)
        } else {
            SdvStatus::with_message(
                SdvStatusCode::Internal,
                format!("Binder Error {binder_status}"),
            )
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
        eprintln!("{status:?}");
    }

    #[test]
    fn create_status_with_error_message() {
        let status =
            SdvStatus::with_message(SdvStatusCode::AlreadyExists, "Service already registered");
        assert_eq!(SdvStatusCode::AlreadyExists, status.status_code());
    }

    #[test]
    fn create_status_with_cause() {
        let cause = SdvStatus::new(SdvStatusCode::AlreadyExists);

        let status = SdvStatus::with_cause(SdvStatusCode::Internal, cause);

        assert_eq!(SdvStatusCode::Internal, status.status_code());
        assert!(status.has_cause());
        assert_eq!(
            status.to_string(),
            "SdvStatusCode::Internal(13) (caused by SdvStatusCode::AlreadyExists(6))"
        );
    }

    #[test]
    fn create_status_with_cause_and_message() {
        let cause = SdvStatus::new(SdvStatusCode::AlreadyExists);

        let status = SdvStatus::with_cause_and_message(
            SdvStatusCode::Internal,
            cause,
            "Internal error occurred",
        );

        assert_eq!(SdvStatusCode::Internal, status.status_code());
        assert!(status.has_cause());
        assert_eq!(
            status.to_string(),
            "SdvStatusCode::Internal(13): Internal error occurred (caused by SdvStatusCode::AlreadyExists(6))"
        );
    }

    #[test]
    fn test_display_trait_no_message() {
        let status = SdvStatus::new(SdvStatusCode::AlreadyExists);
        assert_eq!(format!("{status}"), "SdvStatusCode::AlreadyExists(6)");
    }

    #[test]
    fn test_display_trait_ascii_encoded_message() {
        let status =
            SdvStatus::with_message(SdvStatusCode::AlreadyExists, "Service Foo already registered");
        assert_eq!(
            format!("{status}"),
            "SdvStatusCode::AlreadyExists(6): Service Foo already registered"
        );
    }

    #[test]
    fn test_display_trait_utf8_encoded_message() {
        let status =
            SdvStatus::with_message(SdvStatusCode::AlreadyExists, "❌ Service Foo déjà enregistré");
        assert_eq!(
            format!("{status}"),
            "SdvStatusCode::AlreadyExists(6): ❌ Service Foo déjà enregistré"
        );
    }

    #[test]
    fn convert_binder_status_code_to_status_ok() {
        let status = SdvStatus::from(BinderStatusCode::OK);
        assert_eq!(status.to_string(), "SdvStatusCode::Ok(0)");
    }
    #[test]
    fn convert_binder_status_code_to_status_error() {
        let cases = vec![
            (BinderStatusCode::NO_MEMORY, "NO_MEMORY: "),
            (BinderStatusCode::INVALID_OPERATION, "INVALID_OPERATION: "),
            (BinderStatusCode::BAD_VALUE, "BAD_VALUE: "),
            (BinderStatusCode::BAD_TYPE, "BAD_TYPE: "),
            (BinderStatusCode::NAME_NOT_FOUND, "NAME_NOT_FOUND: "),
            (BinderStatusCode::PERMISSION_DENIED, "PERMISSION_DENIED: "),
            (BinderStatusCode::NO_INIT, "NO_INIT: "),
            (BinderStatusCode::ALREADY_EXISTS, "ALREADY_EXISTS: "),
            (BinderStatusCode::DEAD_OBJECT, "DEAD_OBJECT: "),
            (BinderStatusCode::FAILED_TRANSACTION, "FAILED_TRANSACTION: "),
            (BinderStatusCode::BAD_INDEX, "BAD_INDEX: "),
            (BinderStatusCode::NOT_ENOUGH_DATA, "NOT_ENOUGH_DATA: "),
            (BinderStatusCode::WOULD_BLOCK, "WOULD_BLOCK: "),
            (BinderStatusCode::TIMED_OUT, "TIMED_OUT: "),
            (BinderStatusCode::UNKNOWN_TRANSACTION, "UNKNOWN_TRANSACTION: "),
            (BinderStatusCode::FDS_NOT_ALLOWED, "FDS_NOT_ALLOWED: "),
            (BinderStatusCode::UNEXPECTED_NULL, "UNEXPECTED_NULL: "),
        ];

        for (binder_status_code, status_code_str) in cases {
            let status = SdvStatus::from(binder_status_code);
            assert_eq!(
                status.to_string(),
                format!(
                    "SdvStatusCode::Internal(13): Binder Error Status(-129, EX_TRANSACTION_FAILED): '{status_code_str}'"
                )
            );
        }
    }

    #[test]
    fn convert_binder_status_to_status_ok() {
        let status = SdvStatus::from(::binder::Status::ok());
        assert_eq!(status.to_string(), "SdvStatusCode::Ok(0)");
    }

    #[test]
    fn convert_binder_status_to_status_err() {
        let binder_status = ::binder::Status::new_service_specific_error_str(-2, Some("foo bar"));
        let status = SdvStatus::from(binder_status);
        assert_eq!(
            status.to_string(),
            "SdvStatusCode::Internal(13): Binder Error Status(-8, EX_SERVICE_SPECIFIC): '-2: foo bar'"
        );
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
