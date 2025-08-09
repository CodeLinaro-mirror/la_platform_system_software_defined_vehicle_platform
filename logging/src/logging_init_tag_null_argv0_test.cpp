// Copyright 2023 Google LLC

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
