/*
 * Copyright (C) 2023 Google Inc. All Rights Reserved.
 */

// This include must be first to catch any missing includes inside
#include <libsdvrpc/libsdvrpc.h>

#include <aidl/IRpcTest.h>
#include <android-base/logging.h>
#include <android/binder_process.h>
#include <gtest/gtest.h>

namespace android::sdv::rpc::test {

using aidl::IRpcTest;
using aidl::IRpcTestDefault;

#define ASSERT_FAILED_CHECK(statement) \
    ASSERT_EXIT(statement, ::testing::KilledBySignal(SIGABRT), "")

#if defined(__clang__)
// We want to make sure library doesn't misbehave on null input
#pragma clang diagnostic ignored "-Wnonnull"
#endif

TEST(CppApi, AddNull) {
    ASSERT_FAILED_CHECK(addService<IRpcTest>(nullptr));
    ASSERT_FAILED_CHECK(addService<IRpcTest>(nullptr, {}));
}

TEST(CppApi, AddNotDefined) {
    auto service = ndk::SharedRefBase::make<IRpcTestDefault>();
    ASSERT_FAILED_CHECK(addService(service, "notdefined"));
}

TEST(CppApi, GetNotDefined) {
    ASSERT_FAILED_CHECK(checkService<IRpcTest>("notdefined"));
}

TEST(CApi, AddNull) {
    auto service = ndk::SharedRefBase::make<IRpcTestDefault>();
    ASSERT_FAILED_CHECK(ASDV_addService(nullptr, "default"));
    ASSERT_FAILED_CHECK(ASDV_addService(nullptr, nullptr));
    ASSERT_FAILED_CHECK(ASDV_addService(service->asBinder().get(), nullptr));
}

TEST(CApi, GetNull) {
    ASSERT_FAILED_CHECK(ASDV_checkService(nullptr));
}

TEST(CApi, ThreadPoolSettingsFail) {
    ABinderProcess_startThreadPool();
    ASSERT_FAILED_CHECK(ASDV_setAutoThreadPool(false));
}

extern "C" int main(int argc, char** argv) {
    base::SetDefaultTag("rpc-test");
    base::SetMinimumLogSeverity(base::VERBOSE);
    ::testing::InitGoogleTest(&argc, argv);
    return RUN_ALL_TESTS();
}

}  // namespace android::sdv::rpc::test
