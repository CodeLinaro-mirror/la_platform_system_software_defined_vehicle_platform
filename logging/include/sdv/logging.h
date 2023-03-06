#pragma once

#include <android-base/logging.h>

namespace android {
namespace sdv {

using ::android::base::SetDefaultTag;
using ::android::base::SetMinimumLogSeverity;

} // namespace sdv
} // namespace android

/// Compile-time minimum log level selector.
///
/// Set to VERBOSE/DEBUG/INFO/WARNING/ERROR/FATAL to let the compiler optimize
/// out less important logs.
#ifndef SDV_LOG_MINIMUM_COMPILE_TIME_SEVERITY
#define SDV_LOG_MINIMUM_COMPILE_TIME_SEVERITY VERBOSE
#endif

#undef LOG
#define LOG(severity)                                                          \
  if (SEVERITY_LAMBDA(severity) >=                                             \
      SEVERITY_LAMBDA(SDV_LOG_MINIMUM_COMPILE_TIME_SEVERITY))                  \
  LOGGING_PREAMBLE(severity) && LOG_STREAM(severity)
