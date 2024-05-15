// Copyright 2024 Google LLC

//! SDV error Rust APIs

use num_traits::FromPrimitive;
use sdv_status_sys as sys;

use core::ffi::c_char;
use std::ffi::{CStr, CString};
use std::fmt::{self, Debug, Display};
use std::ptr::NonNull;

/// SDV error status codes.
#[derive(Clone, Debug, PartialEq, PartialOrd, Eq, Hash, num_derive::FromPrimitive)]
#[repr(i32)]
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

/// SDV error type.
#[derive(thiserror::Error)]
pub struct SdvStatus(NonNull<sys::ASDV_Status>);

impl SdvStatus {
    /// Creates a new `SdvStatus` without an error message.
    pub fn new(code: SdvStatusCode) -> SdvStatus {
        // SAFETY: ASDV_Status_create() always returns a new, heap allocated
        // pointer to an `ASDV_Status` object. And the pointer is immediately
        // stored in the SdvStatus that has a Drop trait implementation for
        // proper cleanup.
        let c_status: *mut sys::ASDV_Status =
            unsafe { sys::ASDV_Status_create(code as i32, std::ptr::null_mut()) };
        SdvStatus(NonNull::new(c_status).expect("ASDV_Status_create() never returns NULL"))
    }

    /// Creates a new SdvStatus with a human readable error message.
    ///
    /// This function panics if the message contain any NUL byte.
    pub fn with_message<T: AsRef<str>>(code: SdvStatusCode, message: T) -> SdvStatus {
        let c_message =
            CString::new(message.as_ref()).expect("The error message cannot contain any NUL byte");
        // SAFETY: ASDV_Status_create() always returns a new, heap allocated
        // pointer to an `ASDV_Status` object.
        let c_status =
            unsafe { sys::ASDV_Status_create(code as i32, c_message.as_ptr() as *mut c_char) };
        SdvStatus(NonNull::new(c_status).expect("ASDV_Status_create() never returns NULL"))
    }

    /// Gets the status code.
    pub fn status_code(&self) -> SdvStatusCode {
        // SAFETY: `SdvStatus` always contains a valid pointer.
        let c_status_code = unsafe { sys::ASDV_Status_getStatus(self.0.as_ptr()) };
        SdvStatusCode::from_i32(c_status_code).expect("ASDV_Status always owns a valid status")
    }
}

// SAFETY: The `ASDV_Status` that the `SdvStatus` points to must have an entirely
// thread-safe API for the duration of the `ASDV_Status` object's lifetime. We
// ensure this by not allowing mutation of a `SdvStatus` in Rust, and we're the
// owner of our `ASDV_Status` objects so outside code should not be mutating
// them underneath SdvStatus.
unsafe impl Send for SdvStatus {}

// SAFETY: `SdvStatus` always contains an owning pointer to a global, immutable,
// interned `ASDV_Status`.
unsafe impl Sync for SdvStatus {}

impl Drop for SdvStatus {
    fn drop(&mut self) {
        // SAFETY: `SdvStatus` always contains a valid pointer.
        unsafe {
            sys::ASDV_Status_destroy(self.0.as_mut());
        }
    }
}

impl Display for SdvStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?}", self.status_code())
    }
}

impl Debug for SdvStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // SAFETY: `SdvStatus` always contains a valid pointer to ASDV_Status;
        let c_message_ptr = unsafe { sys::ASDV_Status_getMessage(self.0.as_ptr()) };
        if c_message_ptr.is_null() {
            write!(f, "{:?}", self.status_code())
        } else {
            // SAFETY: `c_message_ptr`, if not NULL, always points to a valid
            // NUL-terminated C string owned by `ASDV_Status`.
            let message = unsafe { CStr::from_ptr(c_message_ptr).to_string_lossy() };
            write!(f, "{:?}: {}", self.status_code(), message)
        }
    }
}

/// SDV result type.
pub type SdvResult<T> = std::result::Result<T, SdvStatus>;

#[cfg(test)]
mod tests {
    use super::*;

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
            assert_eq!(status, SdvStatusCode::from_i32(status_code).unwrap())
        }
    }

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
    #[should_panic(expected = "The error message cannot contain any NUL byte")]
    fn create_status_panics_with_invalid_message() {
        let _ = SdvStatus::with_message(SdvStatusCode::AlreadyExists, "helloworld\0");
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
}
