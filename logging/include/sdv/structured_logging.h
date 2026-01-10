/*
 * Copyright (C) 2026 The Android Open Source Project
 *
 * Licensed under the Apache License, Version 2.0 (the "License");
 * you may not use this file except in compliance with the License.
 * You may obtain a copy of the License at
 *
 *     http://www.apache.org/licenses/LICENSE-2.0
 *
 * Unless required by applicable law or agreed to in writing, software
 * distributed under the License is distributed on an "AS IS" BASIS,
 * WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
 * See the License for the specific language governing permissions and
 * limitations under the License.
 */

#pragma once

#include <android-base/logging.h>
#include <log/log_event_list.h>

namespace android::sdv::internal {

/// An RAII wrapper that writes the log in destructor.
///
/// Use the `STRUCTURED_LOG` macro instead of referencing this directly.
///
/// Note: this class is API-compatible with liblog's android_log_event_list,
/// which is not available to vendor/product code.
class StructuredLog {
public:
    /// @param tag is a numeric tag ID attached to the log message. It will be
    ///            mapped to a tag name (string) using /system/etc/event-log-tags
    ///            file. To add a custom mapping, use the "logtags:" entry in
    ///            Android.bp file.
    explicit StructuredLog(int tag) { ctx = create_android_logger(static_cast<uint32_t>(tag)); }
    ~StructuredLog() {
        if (write(LOG_ID_EVENTS) < 0) {
            LOG(ERROR) << "Failed to write structured log";
        }
        android_log_destroy(&ctx);
    }

    /* return errors or transmit status */
    int status() const { return ret; }

    int begin() {
        int retval = android_log_write_list_begin(ctx);
        if (retval < 0) ret = retval;
        return ret;
    }
    int end() {
        int retval = android_log_write_list_end(ctx);
        if (retval < 0) ret = retval;
        return ret;
    }

    StructuredLog& operator<<(int32_t value) {
        int retval = android_log_write_int32(ctx, value);
        if (retval < 0) ret = retval;
        return *this;
    }

    StructuredLog& operator<<(uint32_t value) {
        int retval = android_log_write_int32(ctx, static_cast<int32_t>(value));
        if (retval < 0) ret = retval;
        return *this;
    }

    StructuredLog& operator<<(bool value) {
        int retval = android_log_write_int32(ctx, value ? 1 : 0);
        if (retval < 0) ret = retval;
        return *this;
    }

    StructuredLog& operator<<(int64_t value) {
        int retval = android_log_write_int64(ctx, value);
        if (retval < 0) ret = retval;
        return *this;
    }

    StructuredLog& operator<<(uint64_t value) {
        int retval = android_log_write_int64(ctx, static_cast<int64_t>(value));
        if (retval < 0) ret = retval;
        return *this;
    }

    StructuredLog& operator<<(const char* value) {
        int retval = android_log_write_string8(ctx, value);
        if (retval < 0) ret = retval;
        return *this;
    }

    StructuredLog& operator<<(const std::string& value) {
        int retval = android_log_write_string8_len(ctx, value.data(), value.length());
        if (retval < 0) ret = retval;
        return *this;
    }

    StructuredLog& operator<<(float value) {
        int retval = android_log_write_float32(ctx, value);
        if (retval < 0) ret = retval;
        return *this;
    }

    int operator<<(log_id_t id) {
        write(id);
        android_log_destroy(&ctx);
        return ret;
    }

private:
    int write(log_id_t id = LOG_ID_EVENTS) {
        /* facilitate -EBUSY retry */
        if ((ret == -EBUSY) || (ret > 0)) ret = 0;
        int retval = android_log_write_list(ctx, id);
        /* existing errors trump transmission errors */
        if (!ret) ret = retval;
        return ret;
    }

    android_log_context ctx;
    int ret = 0;

    StructuredLog(const StructuredLog&) = delete;
    StructuredLog& operator=(const StructuredLog&) = delete;
    StructuredLog(StructuredLog&&) = delete;
    StructuredLog& operator=(StructuredLog&&) = delete;
};

}  // namespace android::sdv::internal

#ifndef SDV_LOG_MINIMUM_COMPILE_TIME_SEVERITY
#define SDV_LOG_MINIMUM_COMPILE_TIME_SEVERITY VERBOSE
#endif

/// Write a structured log at INFO level. Can be disabled at compile time with
/// SDV_LOG_MINIMUM_COMPILE_TIME_SEVERITY.
///
/// Example usage:
///
///    constexpr int kTag = 1000000;
///    STRUCTURED_LOG(kTag) << 1 << "foo";
#define STRUCTURED_LOG(tag)                                                                        \
    if constexpr (SEVERITY_LAMBDA(SDV_LOG_MINIMUM_COMPILE_TIME_SEVERITY) <= ::android::base::INFO) \
    ::android::sdv::internal::StructuredLog(tag)
