// Copyright 2025 Google LLC

#include "gtest/gtest.h"
#include "sdv/logging.h"

#include <optional>
#include <string>

// Default tag initialization depends on global process state, so it must be
// tested as a separate executable.
TEST(SdvInitLoggingWithTag, DoesNotUpdateDefaultTagOnSecondCall) {
    std::optional<std::string> actual_tag;
    auto sink = [&](auto, auto, const char* tag, auto, auto, auto) { actual_tag = tag; };

    android::sdv::InitLoggingWithTag("firsttag");
    android::sdv::InitLoggingWithTag("secondtag", sink);
    LOG(INFO) << "test";

    ASSERT_EQ(actual_tag, "firsttag");
}
