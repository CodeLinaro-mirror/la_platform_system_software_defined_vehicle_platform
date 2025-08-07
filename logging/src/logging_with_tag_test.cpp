// Copyright 2025 Google LLC

#include "gtest/gtest.h"
#include "sdv/logging.h"

#include <optional>
#include <string>
#include <string_view>

using android::base::LogId;
using android::base::LogSeverity;

TEST(SdvInitLoggingWithTag, RedirectsLogsToCustomSink) {
    std::optional<LogSeverity> actual_severity;
    std::optional<std::string> actual_tag;
    std::optional<std::string> actual_message;
    auto sink = [&](LogId /*log_id*/, LogSeverity severity, const char* tag, const char* /*file*/,
                    unsigned /*line*/, const char* message) {
        actual_severity = severity;
        actual_tag = tag;
        actual_message = message;
    };

    android::sdv::InitLoggingWithTag("testtag", std::move(sink));
    LOG(INFO) << "test";

    ASSERT_EQ(actual_severity, android::base::INFO);
    ASSERT_EQ(actual_tag, "testtag");
    ASSERT_EQ(actual_message, "test");
}

TEST(SdvInitLoggingWithTag, UpdatesSinkOnSecondCall) {
    constexpr std::string_view kTestLog = "test";

    bool sink1_called = false;
    auto sink1 = [&](LogId /*log_id*/, LogSeverity /*severity*/, const char* /*tag*/,
                     const char* /*file*/, unsigned /*line*/, const char* message) {
        // Logger initialization itself may log something, ignore that.
        if (message == kTestLog) {
            sink1_called = true;
        }
    };
    bool sink2_called = false;
    auto sink2 = [&](LogId /*log_id*/, LogSeverity /*severity*/, const char* /*tag*/,
                     const char* /*file*/, unsigned /*line*/, const char* message) {
        // Logger initialization itself may log something, ignore that.
        if (message == kTestLog) {
            sink2_called = true;
        }
    };

    android::sdv::InitLoggingWithTag("any", std::move(sink1));
    android::sdv::InitLoggingWithTag("any", std::move(sink2));
    LOG(INFO) << kTestLog;

    ASSERT_FALSE(sink1_called);
    ASSERT_TRUE(sink2_called);
}

TEST(SdvInitLoggingWithTag, CallsCustomAborterOnFatalLog) {
    bool aborter_called = false;
    // For testing we ignore that the aborter should generally not return
    auto aborter = [&](const char*) { aborter_called = true; };

    android::sdv::InitLoggingWithTag("any", android::base::LogdLogger(), std::move(aborter));
    LOG(FATAL) << "test";
    ASSERT_TRUE(aborter_called);
}

TEST(SdvInitLoggingWithTag, DoesNotCallCustomAborterOnNonFatalLog) {
    bool aborter_called = false;
    // For testing we ignore that the aborter should generally not return
    auto aborter = [&](const char*) { aborter_called = true; };

    android::sdv::InitLoggingWithTag("any", android::base::LogdLogger(), std::move(aborter));
    LOG(ERROR) << "test";
    ASSERT_FALSE(aborter_called);
}

TEST(SdvInitLoggingWithTag, UpdatesAborterOnSecondCall) {
    bool aborter1_called = false;
    bool aborter2_called = false;
    // For testing we ignore that the aborter should generally not return
    auto aborter1 = [&](const char*) { aborter1_called = true; };
    auto aborter2 = [&](const char*) { aborter2_called = true; };

    android::sdv::InitLoggingWithTag("any", android::base::LogdLogger(), std::move(aborter1));
    android::sdv::InitLoggingWithTag("any", android::base::LogdLogger(), std::move(aborter2));
    LOG(FATAL) << "test";

    ASSERT_FALSE(aborter1_called);
    ASSERT_TRUE(aborter2_called);
}
