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

namespace android::sdv {

/// Initializes the logging framework.
///
/// Applications should call this soon after starting up. Only the first call
/// sets the default log tag, additional calls will only update the logger and
/// aborter.
///
/// Note: if a C++ application does not call this, logs from Rust libraries used
/// internally may be dropped.
///
/// @param argv A NULL-terminated array of application's command-line arguments.
///             If not NULL, the application name from argv[0] is used as the
///             default log tag.
/// @param logger A function used as a log sink. The default value forwards log
///               messages to system logd daemon.
/// @param aborter A function called when a FATAL log gets logged. Should
///                terminate the application. The default value calls abort().
void InitLogging(
    char* argv[],
    ::android::base::LogFunction&& logger = ::android::base::LogdLogger(),
    ::android::base::AbortFunction&& aborter = ::android::base::DefaultAborter);

/// Initializes the logging framework with a log tag. Only the first call
/// sets the log tag, additional calls will only update the logger and aborter.
///
/// Applications should call this soon after starting up.
///
/// Note: if a C++ application does not call this, logs from Rust libraries used
/// internally may be dropped.
///
/// @param tag A string used as log tag.
/// @param logger A function used as a log sink. The default value forwards log
///               messages to system logd daemon.
/// @param aborter A function called when a FATAL log gets logged. Should
///                terminate the application. The default value calls abort().
void InitLoggingWithTag(const std::string& tag,
                        ::android::base::LogFunction&& logger = ::android::base::LogdLogger(),
                        ::android::base::AbortFunction&& aborter = ::android::base::DefaultAborter);

using ::android::base::SetDefaultTag;
using ::android::base::SetMinimumLogSeverity;

}  // namespace android::sdv

/// Compile-time minimum log level selector.
///
/// Set to VERBOSE/DEBUG/INFO/WARNING/ERROR/FATAL to let the compiler optimize
/// out less important logs.
#ifndef SDV_LOG_MINIMUM_COMPILE_TIME_SEVERITY
#define SDV_LOG_MINIMUM_COMPILE_TIME_SEVERITY VERBOSE
#endif

#undef LOG
#define LOG(severity)                                         \
  if (SEVERITY_LAMBDA(severity) >=                            \
      SEVERITY_LAMBDA(SDV_LOG_MINIMUM_COMPILE_TIME_SEVERITY)) \
  LOGGING_PREAMBLE(severity) && LOG_STREAM(severity)
