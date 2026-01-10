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

//! Rust implementation of SDV error C APIs

use core::ffi::c_char;
use std::ffi::{CStr, CString};
use std::mem::ManuallyDrop;
use std::ptr::NonNull;
use std::sync::Arc;

/// OK does not indicate an error; this value is returned on success. It is
/// typical to check for this value before proceeding on any given call
/// across an API boundary. To check this value, use the
/// `ASDV_Status_isOk()` function rather than inspecting the raw code.
pub const ASDV_STATUS_OK: i32 = 0;

/// CANCELLED indicates the operation was cancelled, typically by the caller.
pub const ASDV_STATUS_CANCELLED: i32 = 1;

/// UNKNOWN indicates an unknown error occurred. In general, more specific errors
/// should be raised, if possible. Errors raised by APIs that do not return
/// enough error information may be converted to this error.
pub const ASDV_STATUS_UNKNOWN: i32 = 2;

/// INVALID_ARGUMENT indicates the caller specified an invalid argument, such as a
/// malformed filename. Note that use of such errors should be narrowly limited
/// to indicate the invalid nature of the arguments themselves. Errors with
/// validly formed arguments that may cause errors with the state of the
/// receiving system should be denoted with FAILED_PRECONDITION instead.
pub const ASDV_STATUS_INVALID_ARGUMENT: i32 = 3;

/// DEADLINE_EXCEEDED indicates a deadline expired before the operation could
/// complete. For operations that may change state within a system, this error
/// may be returned even if the operation has completed successfully. For
/// example, a successful response from a server could have been delayed long
/// enough for the deadline to expire.
pub const ASDV_STATUS_DEADLINE_EXCEEDED: i32 = 4;

/// NOT_FOUND indicates some requested entity was not found.
///
/// NOT_FOUND is useful if a request should be denied for an entire class of
/// users, such as during a gradual feature rollout or undocumented allow list.
/// If a request should be denied for specific sets of users, such as through
/// user-based access control, use PERMISSION_DENIED instead.
pub const ASDV_STATUS_NOT_FOUND: i32 = 5;

/// ALREADY_EXISTS indicates that the entity a caller attempted to create (such
/// as a file or directory) is already present.
pub const ASDV_STATUS_ALREADY_EXISTS: i32 = 6;

/// PERMISSION_DENIED indicates that the caller does not have permission to
/// execute the specified operation. Note that this error is different than an
/// error due to an *un*authenticated user. This error code does not imply the
/// request is valid or the requested entity exists or satisfies any other
/// pre-conditions.
///
/// PERMISSION_DENIED must not be used for rejections caused by exhausting some
/// resource. Instead, use RESOURCE_EXHAUSTED for those errors.
/// PERMISSION_DENIED must not be used if the caller cannot be identified.
/// Instead, use `kUnauthenticated` for those errors.
pub const ASDV_STATUS_PERMISSION_DENIED: i32 = 7;

/// RESOURCE_EXHAUSTED indicates some resource has been exhausted, perhaps a
/// per-user quota, or perhaps the entire file system is out of space.
pub const ASDV_STATUS_RESOURCE_EXHAUSTED: i32 = 8;

/// FAILED_PRECONDITION" indicates that the operation was rejected because the
/// system is not in a state required for the operation's execution. For
/// example, a directory to be deleted may be non-empty, an "rmdir" operation is
/// applied to a non-directory, etc.
///
/// Some guidelines that may help a service implementer in deciding between
/// FAILED_PRECONDITION, ABORTED, and UNAVAILABLE:
///
///  (a) Use UNAVAILABLE if the client can retry just the failing call.
///  (b) Use ABORTED if the client should retry at a higher transaction level
///      (such as when a client-specified test-and-set fails, indicating the
///      client should restart a read-modify-write sequence).
///  (c) Use FAILED_PRECONDITION if the client should not retry until the system
///      state has been explicitly fixed. For example, if a "rmdir" fails
///      because the directory is non-empty, `kFailedPrecondition` should be
///      returned since the client should not retry unless the files are deleted
///      from the directory.
pub const ASDV_STATUS_FAILED_PRECONDITION: i32 = 9;

/// ABORTED indicates the operation was aborted, typically due to a concurrency
/// issue such as a sequencer check failure or a failed transaction.
///
/// See the guidelines above for deciding between FAILED_PRECONDITION, ABORTED,
/// and UNAVAILABLE.
pub const ASDV_STATUS_ABORTED: i32 = 10;

/// OUT_OF_RANGE indicates the operation was attempted past the valid range,
/// such as seeking or reading past an end-of-file.
///
/// Unlike INVALID_ARGUMENT, this error indicates a problem that may be fixed if
/// the system state changes. For example, a 32-bit file system will generate
/// INVALID_ARGUMENT if asked to read at an offset that is not in the range
/// [0,2^32-1], but it will generate OUT_OF_RANGE if asked to read from an
/// offset past the current file size.
///
/// There is a fair bit of overlap between FAILED_PRECONDITION and OUT_OF_RANGE.
/// We recommend using OUT_OF_RANGE (the more specific error) when it applies so
/// that callers who are iterating through a space can easily look for an
/// OUT_OF_RANGE error to detect when they are done.
pub const ASDV_STATUS_OUT_OF_RANGE: i32 = 11;

/// UNIMPLEMENTED indicates the operation is not implemented or supported in
/// this service. In this case, the operation should not be re-attempted.
pub const ASDV_STATUS_UNIMPLEMENTED: i32 = 12;

/// INTERNAL indicates an internal error has occurred and some invariants
/// expected by the underlying system have not been satisfied. This error code is
/// reserved for serious errors.
pub const ASDV_STATUS_INTERNAL: i32 = 13;

/// UNAVAILABLE indicates the service is currently unavailable and that this is
/// most likely a transient condition. An error such as this can be corrected by
/// retrying with a backoff scheme. Note that it is not always safe to retry
/// non-idempotent operations.
///
/// See the guidelines above for deciding between FAILED_PRECONDITION, ABORTED,
/// and UNAVAILABLE.
pub const ASDV_STATUS_UNAVAILABLE: i32 = 14;

/// DATA_LOSS indicates that unrecoverable data loss or corruption has occurred.
/// As this error is serious, proper alerting should be attached to errors such
/// as this.
pub const ASDV_STATUS_DATA_LOSS: i32 = 15;

/// UNAUTHENTICATED indicates that the request does not have valid
/// authentication credentials for the operation. Correct the authentication and
/// try again.
pub const ASDV_STATUS_UNAUTHENTICATED: i32 = 16;

/// Maximum defined ASDV_STATUS value.  Used to verify that downstream code that
/// converts status codes covers all defined codes.
///
/// When new status codes are added:
///   - This value MUST be updated to the new max known code.
///   - libsdv_status_cpp/status.cpp mustbe updated to incorporate the
///     new codes in the SdvStatus(sdv_status_t) constructor.
pub const ASDV_STATUS_MAX: i32 = 16;

/// SDV error status code.
#[allow(non_camel_case_types)]
pub type sdv_status_t = i32;

/// SDV error type.
#[allow(non_camel_case_types)]
pub struct ASDV_Status {
    status: sdv_status_t,
    message: Option<CString>,
}

/// Create an ASDV_Status with the provided error code and message.
///
/// # Safety
/// The caller guarantees that `message` pointer is either NULL or a valid
/// NUL-terminated C string.
///
/// This function always returns a valid heap-allocated ASDV_Status. It aborts
/// if an invalid status code is provided; or it fails to allocate the object on
/// the heap. The caller is responsible for freeing the returned object.
///
/// # CAUTION
///
/// The error message for C APIs is an experimental feature that we are testing
/// right now, and it may need to be removed in the future, and consequently API
/// surface can be reshaped to accommodate that.
#[no_mangle]
pub unsafe extern "C" fn ASDV_Status_create(
    status_code: sdv_status_t,
    message: Option<NonNull<c_char>>,
) -> NonNull<ASDV_Status> {
    // Panics if the provided status code is invalid.
    if !(ASDV_STATUS_OK..=ASDV_STATUS_UNAUTHENTICATED).contains(&status_code) {
        panic!("Invalid status code: {status_code}");
    }

    let status = match message {
        Some(p) => {
            // SAFETY: The caller guarantees that the `message` pointer is a
            // valid NUL-terminated C string.
            let message_cstr = unsafe { CStr::from_ptr(p.as_ptr()) };
            ASDV_Status { status: status_code, message: Some(message_cstr.to_owned()) }
        }
        None => ASDV_Status { status: status_code, message: None },
    };
    let ptr = Arc::into_raw(Arc::new(status)) as *mut ASDV_Status;
    NonNull::new(ptr).expect("Arc::into_raw() returns a valid pointer")
}

/// Creates an OK status.
#[no_mangle]
pub extern "C" fn ASDV_Status_createOk() -> NonNull<ASDV_Status> {
    // SAFETY: `ASDV_Status_create()` takes a `nullptr` to create an
    // `ASDV_Status` with no error message.
    unsafe { ASDV_Status_create(ASDV_STATUS_OK, None) }
}

// Acquires a reference-counted pointer to ASDV_Status
//
// See https://mozilla.github.io/uniffi-rs/internals/object_references.html
//
/// # Safety
// The caller guarantees that `status` is a valid pointer created with
// ASDV_Status_create().
unsafe fn get_status_ref(status: Option<NonNull<ASDV_Status>>) -> Option<Arc<ASDV_Status>> {
    match status {
        Some(inner) => {
            // SAFETY: The caller guarantees that `status` is a valid pointer
            // created with ASDV_Status_create().
            let arc_status = unsafe { Arc::from_raw(inner.as_ptr()) };
            // Rust side is borrowing the Arc and shouldn't drop or decrement the reference count.
            let foreign_arc_status = ManuallyDrop::new(arc_status);
            // The cloned Arc<ASDV_Status> is passed to the Rust code.
            Some(Arc::clone(&*foreign_arc_status))
        }
        None => None,
    }
}

/// Clones an ASDV_Status.
///
/// This function increments the internal reference counter and does not use
/// extra memory. The cloned ASDV_Status must be destroyed with
/// ASDV_Status_destroy() as the original ASDV_Status does.
///
/// # Safety
/// The caller guarantees that `status` is a valid pointer created with
/// ASDV_Status_create().
#[no_mangle]
pub unsafe extern "C" fn ASDV_Status_clone(
    status: Option<NonNull<ASDV_Status>>,
) -> Option<NonNull<ASDV_Status>> {
    // SAFETY: The caller guarantees that `status` is a valid pointer created
    // with ASDV_Status_create().
    match unsafe { get_status_ref(status) } {
        Some(s) => NonNull::new(Arc::into_raw(s) as *mut ASDV_Status),
        None => None,
    }
}

/// Check if an ASDV_Status is Ok.
///
/// # Safety
/// The caller guarantees that `status` is a valid pointer created with
/// ASDV_Status_create().
#[no_mangle]
pub unsafe extern "C" fn ASDV_Status_isOk(status: Option<NonNull<ASDV_Status>>) -> bool {
    // SAFETY: The caller guarantees that `status` is a valid pointer created
    // with ASDV_Status_create().
    unsafe { get_status_ref(status).map(|x| ASDV_STATUS_OK == x.status).unwrap_or(false) }
}

/// Gets the status code of an ASDV_Status.
///
/// # Safety
/// The caller guarantees that `status` is a valid pointer created with
/// ASDV_Status_create().
#[no_mangle]
pub unsafe extern "C" fn ASDV_Status_getStatus(
    status: Option<NonNull<ASDV_Status>>,
) -> sdv_status_t {
    // SAFETY: The caller guarantees that `status` is a valid pointer created
    // with ASDV_Status_create().
    unsafe { get_status_ref(status).map(|x| x.status).unwrap_or(ASDV_STATUS_UNKNOWN) }
}

/// Gets the error message of an ASDV_Status.
///
/// # Safety
/// The caller guarantees that `status` is a valid pointer created with
/// ASDV_Status_create().
///
/// # CAUTION
///
/// The error message for C APIs is an experimental feature that we are testing
/// right now, and it may need to be removed in the future, and consequently API
/// surface can be reshaped to accommodate that.
#[no_mangle]
pub unsafe extern "C" fn ASDV_Status_getMessage(
    status: Option<NonNull<ASDV_Status>>,
) -> Option<NonNull<c_char>> {
    // SAFETY: The caller guarantees that `status` is a valid pointer created
    // with ASDV_Status_create().
    unsafe {
        match get_status_ref(status) {
            Some(inner) => {
                if let Some(msg) = &inner.as_ref().message {
                    NonNull::new(msg.as_ptr() as *mut c_char)
                } else {
                    None // no error message set
                }
            }
            None => None, // `status` is a null pointer
        }
    }
}

/// Deletes an ASDV_Status created by ASDV_Status_create().
///
/// This function decrements the internal reference counter and frees the
/// resources when the counter reaches zero.
///
/// # Safety
/// The caller guarantees that `status` is a valid pointer created with
/// ASDV_Status_create().
#[no_mangle]
pub unsafe extern "C" fn ASDV_Status_destroy(status: Option<NonNull<ASDV_Status>>) {
    if let Some(inner) = status {
        // SAFETY: The caller guarantees that `status` is a valid pointer
        // created with ASDV_Status_create().
        let _ = unsafe { Arc::from_raw(inner.as_ptr()) };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn create_ok_status() {
        unsafe {
            let status = Some(ASDV_Status_createOk());
            assert!(ASDV_Status_isOk(status));
            assert_eq!(ASDV_STATUS_OK, ASDV_Status_getStatus(status));
            ASDV_Status_destroy(status);
        }
    }

    #[test]
    fn create_status_without_error_message() {
        unsafe {
            let status = Some(ASDV_Status_create(ASDV_STATUS_ALREADY_EXISTS, None));
            assert_eq!(ASDV_STATUS_ALREADY_EXISTS, ASDV_Status_getStatus(status));
            ASDV_Status_destroy(status);
        }
    }

    #[test]
    fn create_status_with_error_message() {
        unsafe {
            let status = Some(ASDV_Status_create(
                ASDV_STATUS_ALREADY_EXISTS,
                Some(NonNull::new_unchecked(
                    "Service already registered\0".as_bytes().as_ptr() as *mut i8
                )),
            ));
            assert_eq!(ASDV_STATUS_ALREADY_EXISTS, ASDV_Status_getStatus(status));
            let c_message = ASDV_Status_getMessage(status);
            assert!(c_message.is_some());
            let message = CStr::from_ptr(c_message.unwrap().as_ptr() as *mut i8).to_string_lossy();
            assert_eq!(message, "Service already registered");
            ASDV_Status_destroy(status);
        }
    }

    #[test]
    #[should_panic(expected = "Invalid status code: -1")]
    fn panic_with_invalid_status_code_1() {
        unsafe {
            let status = Some(ASDV_Status_create(ASDV_STATUS_OK - 1, None));
            ASDV_Status_destroy(status);
        }
    }

    #[test]
    #[should_panic(expected = "Invalid status code: 17")]
    fn panic_with_invalid_status_code_2() {
        unsafe {
            let status = Some(ASDV_Status_create(ASDV_STATUS_UNAUTHENTICATED + 1, None));
            ASDV_Status_destroy(status);
        }
    }

    #[test]
    fn clone_status_and_free() {
        unsafe {
            let status = Some(ASDV_Status_create(ASDV_STATUS_ALREADY_EXISTS, None));
            assert_eq!(ASDV_STATUS_ALREADY_EXISTS, ASDV_Status_getStatus(status));
            let status_clone = ASDV_Status_clone(status);
            assert_eq!(status, status_clone);
            ASDV_Status_destroy(status);
            ASDV_Status_destroy(status_clone);
        }
    }
}
