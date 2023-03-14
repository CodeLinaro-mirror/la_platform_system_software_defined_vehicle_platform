/*
 * Copyright 2023 Google LLC
 */

#pragma once

#include <android-base/logging.h>
#include <log/log_event_list.h>

namespace android::sdv {

/// An android_log_event_list RAII wrapper that writes the log in destructor.
///
/// Use the `STRUCTURED_LOG` macro instead of referencing this directly.
class StructuredLog : public android_log_event_list {
public:
  /// @param tag is a numeric tag ID attached to the log message. It will be
  ///            mapped to a tag name (string) using /system/etc/event-log-tags
  ///            file. To add a custom mapping, use the "logtags:" entry in
  ///            Android.bp file.
  StructuredLog(int tag) : android_log_event_list(tag) {}
  ~StructuredLog() {
    if (write(LOG_ID_EVENTS) < 0) {
      LOG(ERROR) << "Failed to write structured log";
    }
  }
};

} // namespace android::sdv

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
#define STRUCTURED_LOG(tag)                                                    \
  if constexpr (SEVERITY_LAMBDA(SDV_LOG_MINIMUM_COMPILE_TIME_SEVERITY) <=      \
                ::android::base::INFO)                                         \
  ::android::sdv::StructuredLog(tag)
