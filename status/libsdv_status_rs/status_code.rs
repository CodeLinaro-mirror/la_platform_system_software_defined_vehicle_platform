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

use num_traits::FromPrimitive;
use sdv_status_sys as sys;
use std::fmt::{self, Debug, Display};

/// SDV error status codes.
#[derive(Copy, Clone, Debug, PartialEq, PartialOrd, Eq, Hash, num_derive::FromPrimitive)]
#[repr(i32)]
#[must_use]
pub enum SdvStatusCode {
    /// The operation completed successfully.
    Ok = sys::ASDV_STATUS_OK as i32,

    /// The operation was cancelled.
    Cancelled = sys::ASDV_STATUS_CANCELLED as i32,

    /// Unknown error.
    Unknown = sys::ASDV_STATUS_UNKNOWN as i32,

    /// Client specified an invalid argument.
    InvalidArgument = sys::ASDV_STATUS_INVALID_ARGUMENT as i32,

    /// Deadline expired before operation could complete.
    DeadlineExceeded = sys::ASDV_STATUS_DEADLINE_EXCEEDED as i32,

    /// Some requested entity was not found.
    NotFound = sys::ASDV_STATUS_NOT_FOUND as i32,

    /// Some entity that we attempted to create already exists.
    AlreadyExists = sys::ASDV_STATUS_ALREADY_EXISTS as i32,

    /// The caller does not have permission to execute the specified operation.
    PermissionDenied = sys::ASDV_STATUS_PERMISSION_DENIED as i32,

    /// Some resource has been exhausted.
    ResourceExhausted = sys::ASDV_STATUS_RESOURCE_EXHAUSTED as i32,

    /// The system is not in a state required for the operation's execution.
    FailedPrecondition = sys::ASDV_STATUS_FAILED_PRECONDITION as i32,

    /// The operation was aborted.
    Aborted = sys::ASDV_STATUS_ABORTED as i32,

    /// Operation was attempted past the valid range.
    OutOfRange = sys::ASDV_STATUS_OUT_OF_RANGE as i32,

    /// Operation is not implemented or not supported.
    Unimplemented = sys::ASDV_STATUS_UNIMPLEMENTED as i32,

    /// Internal error.
    Internal = sys::ASDV_STATUS_INTERNAL as i32,

    /// The service is currently unavailable.
    Unavailable = sys::ASDV_STATUS_UNAVAILABLE as i32,

    /// Unrecoverable data loss or corruption.
    DataLoss = sys::ASDV_STATUS_DATA_LOSS as i32,

    /// The request does not have valid authentication credentials.
    Unauthenticated = sys::ASDV_STATUS_UNAUTHENTICATED as i32,
}

impl SdvStatusCode {
    /// Panics if `self` is not the same as OK value.
    pub fn expect(&self, msg: &'static str) {
        if *self != SdvStatusCode::Ok {
            panic!("{self}: {msg}");
        }
    }

    /// Returns the status-code as the raw C value.
    #[inline]
    pub fn into_raw(self) -> sys::sdv_status_t {
        self as sys::sdv_status_t
    }
}

impl Display for SdvStatusCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let code = *self as i32;
        write!(f, "SdvStatusCode::{self:?}({code})")
    }
}

/// Convert raw sdv_status_t to [SdvStatusCode] values.
/// This function converts any unknown enum values to [SdvStatusCode::Unknown] to provide backwards
/// and forward compatibility with any change in status codes.
impl From<sys::sdv_status_t> for SdvStatusCode {
    fn from(val: sys::sdv_status_t) -> SdvStatusCode {
        SdvStatusCode::from_i32(val).unwrap_or(SdvStatusCode::Unknown)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn create_status_code_from_i32() {
        let v = vec![
            (0, SdvStatusCode::Ok),
            (1, SdvStatusCode::Cancelled),
            (2, SdvStatusCode::Unknown),
            (3, SdvStatusCode::InvalidArgument),
            (4, SdvStatusCode::DeadlineExceeded),
            (5, SdvStatusCode::NotFound),
            (6, SdvStatusCode::AlreadyExists),
            (7, SdvStatusCode::PermissionDenied),
            (8, SdvStatusCode::ResourceExhausted),
            (9, SdvStatusCode::FailedPrecondition),
            (10, SdvStatusCode::Aborted),
            (11, SdvStatusCode::OutOfRange),
            (12, SdvStatusCode::Unimplemented),
            (13, SdvStatusCode::Internal),
            (14, SdvStatusCode::Unavailable),
            (15, SdvStatusCode::DataLoss),
            (16, SdvStatusCode::Unauthenticated),
        ];

        for (status_code, status) in v.into_iter() {
            assert_eq!(SdvStatusCode::from_i32(status_code).unwrap(), status)
        }
    }

    #[test]
    fn create_status_code_from_int() {
        let v = vec![
            (0, SdvStatusCode::Ok),
            (1, SdvStatusCode::Cancelled),
            (2, SdvStatusCode::Unknown),
            (3, SdvStatusCode::InvalidArgument),
            (4, SdvStatusCode::DeadlineExceeded),
            (5, SdvStatusCode::NotFound),
            (6, SdvStatusCode::AlreadyExists),
            (7, SdvStatusCode::PermissionDenied),
            (8, SdvStatusCode::ResourceExhausted),
            (9, SdvStatusCode::FailedPrecondition),
            (10, SdvStatusCode::Aborted),
            (11, SdvStatusCode::OutOfRange),
            (12, SdvStatusCode::Unimplemented),
            (13, SdvStatusCode::Internal),
            (14, SdvStatusCode::Unavailable),
            (15, SdvStatusCode::DataLoss),
            (16, SdvStatusCode::Unauthenticated),
        ];

        for (status_code, status) in v.into_iter() {
            assert_eq!(SdvStatusCode::from(status_code), status)
        }
    }

    #[test]
    fn status_code_into_raw() {
        let v = vec![
            (0, SdvStatusCode::Ok),
            (1, SdvStatusCode::Cancelled),
            (2, SdvStatusCode::Unknown),
            (3, SdvStatusCode::InvalidArgument),
            (4, SdvStatusCode::DeadlineExceeded),
            (5, SdvStatusCode::NotFound),
            (6, SdvStatusCode::AlreadyExists),
            (7, SdvStatusCode::PermissionDenied),
            (8, SdvStatusCode::ResourceExhausted),
            (9, SdvStatusCode::FailedPrecondition),
            (10, SdvStatusCode::Aborted),
            (11, SdvStatusCode::OutOfRange),
            (12, SdvStatusCode::Unimplemented),
            (13, SdvStatusCode::Internal),
            (14, SdvStatusCode::Unavailable),
            (15, SdvStatusCode::DataLoss),
            (16, SdvStatusCode::Unauthenticated),
        ];

        for (status_code, status) in v.into_iter() {
            assert_eq!(status.into_raw(), status_code)
        }
    }

    #[test]
    fn status_code_display() {
        let v = vec![
            ("SdvStatusCode::Ok(0)", SdvStatusCode::Ok),
            ("SdvStatusCode::Cancelled(1)", SdvStatusCode::Cancelled),
            ("SdvStatusCode::Unknown(2)", SdvStatusCode::Unknown),
            ("SdvStatusCode::InvalidArgument(3)", SdvStatusCode::InvalidArgument),
            ("SdvStatusCode::DeadlineExceeded(4)", SdvStatusCode::DeadlineExceeded),
            ("SdvStatusCode::NotFound(5)", SdvStatusCode::NotFound),
            ("SdvStatusCode::AlreadyExists(6)", SdvStatusCode::AlreadyExists),
            ("SdvStatusCode::PermissionDenied(7)", SdvStatusCode::PermissionDenied),
            ("SdvStatusCode::ResourceExhausted(8)", SdvStatusCode::ResourceExhausted),
            ("SdvStatusCode::FailedPrecondition(9)", SdvStatusCode::FailedPrecondition),
            ("SdvStatusCode::Aborted(10)", SdvStatusCode::Aborted),
            ("SdvStatusCode::OutOfRange(11)", SdvStatusCode::OutOfRange),
            ("SdvStatusCode::Unimplemented(12)", SdvStatusCode::Unimplemented),
            ("SdvStatusCode::Internal(13)", SdvStatusCode::Internal),
            ("SdvStatusCode::Unavailable(14)", SdvStatusCode::Unavailable),
            ("SdvStatusCode::DataLoss(15)", SdvStatusCode::DataLoss),
            ("SdvStatusCode::Unauthenticated(16)", SdvStatusCode::Unauthenticated),
        ];

        for (display_str, status) in v.into_iter() {
            assert_eq!(status.to_string(), display_str)
        }
    }

    #[test]
    fn create_status_code_from_int_unknown() {
        let range = -100..-1;
        for status_code in range {
            assert_eq!(SdvStatusCode::from(status_code), SdvStatusCode::Unknown)
        }

        let range = 17..100;
        for status_code in range {
            assert_eq!(SdvStatusCode::from(status_code), SdvStatusCode::Unknown)
        }
    }

    #[test]
    fn status_code_expect_does_not_panic() {
        SdvStatusCode::Ok.expect("this will not panic")
    }

    #[test]
    #[should_panic(expected = "SdvStatusCode::Unknown(2): this will panic")]
    fn status_code_expect_does_panic() {
        SdvStatusCode::Unknown.expect("this will panic")
    }
}
