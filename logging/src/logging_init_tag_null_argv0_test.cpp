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

#include "gtest/gtest.h"
#include "sdv/logging.h"

#include <optional>
#include <string>

// Default tag initialization depends on global process state, so it must be
// tested as a separate executable.
TEST(SdvInitLogging, DefaultTagNotSetIfNullArgv0) {
    std::optional<std::string> actual_tag;
    auto sink = [&](auto, auto, const char* tag, auto, auto, auto) { actual_tag = tag; };
    // Current program name is used as log tag if no log tag is set.
    auto current_program_name = "sdv_core_platform_unit_lib_log_init_null_path_test";

    char* argv[] = {nullptr};
    android::sdv::InitLogging(argv, std::move(sink));
    LOG(INFO) << "test";

    ASSERT_EQ(current_program_name, actual_tag);
}
