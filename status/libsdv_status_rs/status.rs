// Copyright 2024 Google LLC

//! SDV error Rust APIs

use sdv_status_sys as sys;

use core::ffi::c_char;
use std::ffi::{CStr, CString};
use std::fmt::{self, Debug, Display};
use std::ptr::NonNull;

use crate::status_code::SdvStatusCode;

/// SDV error type.
#[derive(thiserror::Error)]
pub struct SdvStatus(NonNull<sys::ASDV_Status>);

impl SdvStatus {
    /// Creates a new `SdvStatus` without an error message.
    pub fn new(code: SdvStatusCode) -> SdvStatus {
        // SAFETY: it is safe to call ASDV_Status_create() with a null pointer to create an
        // ASDV_Status without an error message.
        let c_status: *mut sys::ASDV_Status =
            unsafe { sys::ASDV_Status_create(code as i32, std::ptr::null_mut()) };
        SdvStatus(NonNull::new(c_status).expect("ASDV_Status_create() never returns NULL"))
    }

    /// Creates a new SdvStatus with a human readable error message from the provided raw `sdv_status_t`.
    ///
    /// This function panics if the message contain any NUL byte.
    pub fn with_message<T: AsRef<str>>(code: SdvStatusCode, message: T) -> SdvStatus {
        let c_message =
            CString::new(message.as_ref()).expect("The error message cannot contain any NUL byte");
        // SAFETY: c_message is guaranteed to be a NUL-terminate C string for consumption by ASDV_Status_create.
        let c_status =
            unsafe { sys::ASDV_Status_create(code as i32, c_message.as_ptr() as *mut c_char) };
        SdvStatus(NonNull::new(c_status).expect("ASDV_Status_create() never returns NULL"))
    }

    /// Clones and converts an ASDV_Status into a SdvStatus.
    ///
    /// This function does not takes ownership of the ASDV_Status pointer. You
    /// should call ASDV_Status_destroy() if you do not use the ASDV_Status any
    /// more.
    ///
    /// This API is typically used by Rust wrappers of C APIs that want to
    /// create a SdvStatus from an ASDV_Status.
    ///
    /// # Safety
    ///
    /// The caller guarantees that `c_status` is a valid pointer created with
    /// ASDV_Status_create().
    pub unsafe fn with_c_status(c_status: *mut sys::ASDV_Status) -> SdvStatus {
        // SAFETY:  The caller guarantees that `c_status` is a valid pointer
        // created with ASDV_Status_create().
        let cloned_c_status = unsafe { sys::ASDV_Status_clone(c_status) };
        SdvStatus(NonNull::new(cloned_c_status).expect("The provided ASDV_Status is not NULL"))
    }

    /// Creates a new `SdvStatus` without an error message from the provided raw `sdv_status_t`.
    pub fn from_raw_code(code: sys::sdv_status_t) -> SdvStatus {
        Self::new(code.into())
    }

    /// Creates a new SdvStatus with a human readable error message.
    ///
    /// This function panics if the message contain any NUL byte.
    pub fn from_raw_code_with_message<T: AsRef<str>>(
        code: sys::sdv_status_t,
        message: T,
    ) -> SdvStatus {
        Self::with_message(code.into(), message)
    }

    /// Consumes and converts a SdvStatus into ASDV_Status.
    ///
    /// This leaks the underlying ASDV_Status into the C world where it has to
    /// be freed with ASDV_Status_destroy().
    ///
    /// This API is typically used by Rust implementations of C APIs that need
    /// to pass a SdvStatus over FFI boundaries.
    pub fn into_raw(self) -> *mut sys::ASDV_Status {
        let status = std::mem::ManuallyDrop::new(self);
        status.0.as_ptr()
    }

    /// Checks if the status is OK.
    pub fn is_ok(&self) -> bool {
        self.status_code() == SdvStatusCode::Ok
    }

    /// Gets the status code.
    pub fn status_code(&self) -> SdvStatusCode {
        // SAFETY: `SdvStatus` always contains a valid pointer.
        let c_status_code = unsafe { sys::ASDV_Status_getStatus(self.0.as_ptr()) };
        SdvStatusCode::from(c_status_code)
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

    #[test]
    fn convert_rust_ok_to_c_status() {
        let result: SdvResult<()> = Ok(());
        let status = SdvStatus::from(result);
        let c_status = status.into_raw();

        // SAFETY: test only.
        unsafe {
            assert!(sys::ASDV_Status_isOk(c_status));
            sys::ASDV_Status_destroy(c_status);
        }
    }

    #[test]
    fn convert_rust_err_to_c_status() {
        let result: SdvResult<()> = Err(SdvStatus::new(SdvStatusCode::OutOfRange));
        let status = SdvStatus::from(result);
        let c_status = status.into_raw();

        // SAFETY: test only.
        unsafe {
            assert!(!sys::ASDV_Status_isOk(c_status));
            assert_eq!(sys::ASDV_Status_getStatus(c_status), sys::ASDV_STATUS_OUT_OF_RANGE as i32);
            sys::ASDV_Status_destroy(c_status);
        }
    }

    #[test]
    fn convert_ok_c_status_to_rust_status() {
        // SAFETY: test only.
        unsafe {
            let c_status = sys::ASDV_Status_createOk();
            let status = SdvStatus::with_c_status(c_status);
            assert!(status.is_ok());
            sys::ASDV_Status_destroy(c_status);
        }
    }

    #[test]
    fn convert_err_c_status_to_rust_status() {
        // SAFETY: test only.
        unsafe {
            let c_status =
                sys::ASDV_Status_create(sys::ASDV_STATUS_DATA_LOSS as i32, std::ptr::null_mut());
            let status = SdvStatus::with_c_status(c_status);
            assert!(!status.is_ok());
            assert_eq!(status.status_code(), SdvStatusCode::DataLoss);
            sys::ASDV_Status_destroy(c_status);
        }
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
