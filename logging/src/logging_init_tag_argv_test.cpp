// Copyright 2023 Google LLC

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
