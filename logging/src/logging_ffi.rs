// Copyright 2023 Google LLC

//! C++/Rust interop helpers for the SDV logging library.

use log::trace;

/// Initialize the Rust logger so that Rust code called from C++ can log
/// messages.
///
/// abort_handler is a function that will be called in case of a panic, with the
/// panic info string passed as the argument.
/// * The function pointer must be valid for the entire program runtime.
/// * It must either not return, or never use its argument after returning.
/// * It may be null, in which case a default panic handler will be used.
#[no_mangle]
pub extern "C" fn __sdv_init_rust_logger(
    abort_handler: Option<unsafe extern "C" fn(*const core::ffi::c_char)>,
) {
    // Do not set any default log tag. The default config makes Rust code use
    // the crate name as log tag. For example, logs from this function will be
    // tagged with sdv_log_ffi, because that's the "crate_name" defined in
    // Android.bp.
    //
    // Also, set the log level to most verbose possible to prevent Rust log crate
    // from filtering logs. Underlying liblog will do the filtering anyway,
    // according to the log level set by the C++ code.
    android_logger::init_once(
        android_logger::Config::default().with_max_level(log::LevelFilter::Trace),
    );
    trace!("Rust logger initialized from C++");

    if let Some(abort_handler) = abort_handler {
        std::panic::set_hook(Box::new(move |panic_info| {
            let cstr = std::ffi::CString::new(format!("{}", panic_info))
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
}
