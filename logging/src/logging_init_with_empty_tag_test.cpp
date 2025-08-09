// Copyright 2025 Google LLC

#include "gtest/gtest.h"
#include "sdv/logging.h"

#include <optional>
#include <string>

// Default tag initialization depends on global process state, so it must be
// tested as a separate executable.
TEST(SdvInitLoggingWithTag, DefaultTagNotSetIfEmptyTag) {
    std::optional<std::string> actual_tag;
    auto sink = [&](auto, auto, const char* tag, auto, auto, auto) { actual_tag = tag; };
    // Current program name is used as log tag if no log tag is set.
    auto current_program_name = "sdv_core_platform_unit_lib_log_with_empty_tag_test";

    android::sdv::InitLoggingWithTag("", sink);
    LOG(INFO) << "test";

    ASSERT_EQ(actual_tag, current_program_name);
}
