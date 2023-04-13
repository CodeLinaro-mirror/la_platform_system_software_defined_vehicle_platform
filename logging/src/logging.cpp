// Copyright 2023 Google LLC

#include "sdv/logging.h"

#include <mutex>

extern "C" void __sdv_init_rust_logger(void (*abort_handler)(const char* abort_message));

namespace android::sdv {

using android::base::LogFunction;
using android::base::AbortFunction;

namespace {

std::mutex custom_aborter_mutex;
AbortFunction custom_aborter;

void InvokeCustomAborter(const char* abort_message) {
    std::lock_guard guard(custom_aborter_mutex);
    if (custom_aborter) {
        custom_aborter(abort_message);
    }
}

} // namespace

void InitLogging(char* argv[],
                 LogFunction&& logger,
                 AbortFunction&& aborter) {
    // We can only pass plain functions (without captures) to Rust, but aborter
    // is allowed to have captures. We need to sneak it in through a global.
    {
        std::lock_guard guard(custom_aborter_mutex);
        custom_aborter = std::move(aborter);
    }
    android::base::InitLogging(argv, std::move(logger), InvokeCustomAborter);

    // base::InitLogging call sets the logger function on underlying liblog
    // library, which is also used internally by the Rust logger, so we don't
    // need to do any extra work to redirect Rust logs to the custom logger.
    __sdv_init_rust_logger(InvokeCustomAborter);

    // Underlying liblog defaults to DEFAULT log level value, which makes liblog
    // enable all logs up to VERBOSE level because DEFAULT has lower numeric
    // value. libbase logger, the C++ wrapper built on top of liblog, does its
    // own filtering and handles DEFAULT equivalent to INFO. This makes us log
    // INFO and higher by default in C++, but VERBOSE and higher by default in
    // Rust.
    //
    // By explicitly setting the log level we get rid of the DEFAULT value and
    // make C++ and Rust behave consistently.
    android::base::SetMinimumLogSeverity(android::base::INFO);
}

} // namespace android::sdv
