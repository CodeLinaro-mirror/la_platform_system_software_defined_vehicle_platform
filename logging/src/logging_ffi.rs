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

//! C++/Rust interop helpers for the SDV logging library.

use log::trace;

/// Initializes the Rust logger with a tag so that Rust code called from C++ can log
/// messages with the same log tag.
///
/// `log_tag` will be converted into UTF-8 string and any invalid character (not alphanumeric
///  characters and not among {'-', '_', '@', ':'}) will be converted into underscore '_'.
/// The sanitized log tag is written to `out_buf` and the bytes size is returned.
///
/// `abort_handler` is a function that will be called in case of a panic, with the
/// panic info string passed as the argument.
///
/// # Safety
/// 1. `log_tag` must be a nul-terminated C string
/// 2. if not None, `abort_handler` must be not null and valid for the entire program runtime
/// 3. if not None, `abort_handler` must either not return, or never use its argument after returning
/// 4. `out_buf` must be a valid bytes array with length of `out_buf_len`
#[no_mangle]
pub unsafe extern "C" fn __sdv_init_rust_logger(
    abort_handler: Option<unsafe extern "C" fn(*const core::ffi::c_char)>,
    log_tag: *const core::ffi::c_char,
    out_buf: *mut u8,
    out_buf_len: usize,
) -> usize {
    let log_tag_sanitized = if log_tag.is_null() {
        String::from("")
    } else {
        // SAFETY: The caller guarantees that `log_tag` is a valid nul-terminated C string.
        let log_tag_string = unsafe { std::ffi::CStr::from_ptr(log_tag) };
        let log_tag_utf_8 = std::ffi::CStr::to_string_lossy(log_tag_string);
        log_tag_utf_8.as_ref().replace(|c: char| !c.is_alphanumeric() && !"_-@:".contains(c), "_")
    };

    // Do not set any default log tag. The default config makes Rust code use
    // the crate name as log tag. For example, logs from this function will be
    // tagged with sdv_log_ffi, because that's the "crate_name" defined in
    // Android.bp.
    //
    // Also, set the log level to most verbose possible to prevent Rust log crate
    // from filtering logs. Underlying liblog will do the filtering anyway,
    // according to the log level set by the C++ code.
    let mut logger_config =
        android_logger::Config::default().with_max_level(log::LevelFilter::Trace);
    if log_tag_sanitized.is_empty() {
        logger_config = logger_config.with_tag(log_tag_sanitized.clone());
    }
    android_logger::init_once(logger_config);
    trace!("Rust logger initialized from C++");

    if let Some(abort_handler) = abort_handler {
        std::panic::set_hook(Box::new(move |panic_info| {
            let cstr = std::ffi::CString::new(format!("{panic_info}"))
                .expect("unexpected nullbyte in Rust String");
            // SAFETY:
            // * abort_handler is not null.
            // * The caller has to ensure abort_handler doesn't use its argument
            //   after returning.
            unsafe {
                abort_handler(cstr.as_ptr());
            }
        }));
        trace!("panic handler set");
    }

    if out_buf.is_null() || out_buf_len == 0 {
        return 0;
    }

    let sanitized_tag_bytes = log_tag_sanitized.as_bytes();
    let bytes_to_write = std::cmp::min(sanitized_tag_bytes.len(), out_buf_len - 1);
    if bytes_to_write == 0 {
        return 0;
    }

    // SAFETY: The caller guarantees that `out_buf` is a valid bytes array with length of `out_buf_len`.
    unsafe {
        std::ptr::copy_nonoverlapping(sanitized_tag_bytes.as_ptr(), out_buf, bytes_to_write);
        // Adds the null terminator at the end.
        *out_buf.add(bytes_to_write) = 0;
    }
    bytes_to_write
}
