// Copyright 2023 Google LLC

#include <optional>
#include <string>

#include "sdv/logging.h"

#include "gtest/gtest.h"

// Default tag initialization depends on global process state, so it must be
// tested as a separate executable.
TEST(SdvInitLogging, DoesNotUpdateDefaultTagOnSecondCall) {
  std::optional<std::string> actual_tag;
  auto sink = [&](auto, auto, const char *tag, auto, auto, auto) {
    actual_tag = tag;
  };

  char path1[] = "/first";
  char path2[] = "/second";
  char *argv1[] = {path1, nullptr};
  char *argv2[] = {path2, nullptr};
  android::sdv::InitLogging(argv1, sink);
  android::sdv::InitLogging(argv2, sink);
  LOG(INFO) << "test";

  ASSERT_EQ(std::string("first"), actual_tag);
}
