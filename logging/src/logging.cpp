// Copyright 2023 Google LLC

#include "sdv/logging.h"

#include <libgen.h>

#include <mutex>

extern "C" size_t __sdv_init_rust_logger(void (*abort_handler)(const char* abort_message),
                                         const char* log_tag, char* out_buf, size_t out_buf_len);

namespace android::sdv {

using android::base::LogFunction;
using android::base::AbortFunction;

static std::atomic<bool> g_logger_initialized(false);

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
    std::string tag;
    if (argv != nullptr && argv[0] != nullptr) {
        tag = basename(argv[0]);
    }
    return InitLoggingWithTag(tag, std::move(logger), std::move(aborter));
}

void InitLoggingWithTag(const std::string& tag, LogFunction&& logger, AbortFunction&& aborter) {
    // We can only pass plain functions (without captures) to Rust, but aborter
    // is allowed to have captures. We need to sneak it in through a global.
    {
        std::lock_guard guard(custom_aborter_mutex);
        custom_aborter = std::move(aborter);
    }

    bool expected_initialize_state = false;
    if (!g_logger_initialized.compare_exchange_strong(expected_initialize_state, true)) {
        // Updates only the logger and aborter
        android::base::InitLogging(nullptr, std::move(logger), InvokeCustomAborter);
        return;
    }

    // base::InitLogging call sets the logger function on underlying liblog
    // library, which is also used internally by the Rust logger, so we don't
    // need to do any extra work to redirect Rust logs to the custom logger.
    size_t sanitized_tag_buf_len = tag.size() + sizeof('\0');
    std::vector<char> sanitized_tag_buf(sanitized_tag_buf_len);
    size_t sanitized_tag_size =
            __sdv_init_rust_logger(InvokeCustomAborter, tag.c_str(), sanitized_tag_buf.data(),
                                   sanitized_tag_buf_len);

    if (sanitized_tag_size != 0) {
        std::string sanitized_tag(sanitized_tag_buf.data(), sanitized_tag_size);
        SetDefaultTag(sanitized_tag);
    }

    // Passes |nullptr| as first argument because it is used to extract log tag from the application
    // name from argv[0] which is not needed here.
    android::base::InitLogging(nullptr, std::move(logger), InvokeCustomAborter);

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
