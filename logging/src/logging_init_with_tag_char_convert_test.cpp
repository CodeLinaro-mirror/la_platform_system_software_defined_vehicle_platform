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
#include <string_view>

// Default tag initialization depends on global process state, so it must be
// tested as a separate executable.
TEST(SdvInitLoggingWithTag, InvalidCharactersConvertedToUnderscore) {
    std::optional<std::string> actual_tag;
    auto sink = [&](auto, auto, const char* tag, auto, auto, auto) { actual_tag = tag; };
    auto tag_with_invalid_char = "\x80package.S(e*r)v-i:c_e!@B#u$n%d^l&e";
    auto tag_with_invalid_converted = "_package_S_e_r_v-i:c_e_@B_u_n_d_l_e";

    android::sdv::InitLoggingWithTag(tag_with_invalid_char, std::move(sink));
    LOG(INFO) << "test";

    ASSERT_EQ(actual_tag, tag_with_invalid_converted);
}
