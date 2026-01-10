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

#include <optional>
#include <string>

#include "sdv/logging.h"

#include "gtest/gtest.h"

// Default tag initialization depends on global process state, so it must be
// tested as a separate executable.
TEST(SdvInitLogging, UsesArgv0AsDefaultTag) {
  std::optional<std::string> actual_tag;
  auto sink = [&](auto, auto, const char *tag, auto, auto, auto) {
    actual_tag = tag;
  };

  char path[] = "/some/path/to/application";
  char *argv[] = {path, nullptr};
  android::sdv::InitLogging(argv, std::move(sink));
  LOG(INFO) << "test";

  ASSERT_EQ(std::string("application"), actual_tag);
}
