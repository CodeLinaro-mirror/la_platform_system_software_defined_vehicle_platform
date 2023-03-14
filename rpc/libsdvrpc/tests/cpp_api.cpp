/*
 * Copyright (C) 2023 Google Inc. All Rights Reserved.
 */

// This include must be first to catch any missing includes inside
#include <libsdvrpc/libsdvrpc.h>

#include <aidl/BnRpcTest.h>
#include <android-base/logging.h>
#include <android/binder_process.h>
#include <gtest/gtest.h>

#include <thread>

namespace android::sdv::rpc::test {

using aidl::IRpcTest;
using aidl::IRpcTestDefault;

#define ASSERT_FAILED_CHECK(statement) \
    ASSERT_EXIT(statement, ::testing::KilledBySignal(SIGABRT), "")

#if defined(__clang__)
// We want to make sure library doesn't misbehave on null input
#pragma clang diagnostic ignored "-Wnonnull"
#endif

class RpcTest : public aidl::BnRpcTest {
  public:
    std::vector<std::string> clientNames;

    ndk::ScopedAStatus sayHello(const std::string& in_name, std::string* _aidl_return) override {
        clientNames.push_back(in_name);
        *_aidl_return = in_name;
        return ndk::ScopedAStatus::ok();
    }
};

static std::shared_ptr<RpcTest> createTestService() {
    return ndk::SharedRefBase::make<RpcTest>();
}

static void joinInSeparateThread() {
    std::thread([]() {
        ASDV_joinServices();
    }).detach();
}

TEST(CApi, JoinEmpty) {
    ASDV_joinServices();
    ASDV_joinServices();
}

TEST(CApi, Call) {
    auto service = createTestService();
    auto success = ASDV_addService(service->asBinder().get(), "IRpcTest/inet-loopback");
    ASSERT_TRUE(success);

    joinInSeparateThread();

    auto stub = IRpcTest::fromBinder(ndk::SpAIBinder(ASDV_checkService("IRpcTest/inet-loopback")));
    ASSERT_NE(stub, nullptr);

    std::string aidlReturn;
    auto status = stub->sayHello("myname", &aidlReturn);
    ASSERT_TRUE(status.isOk());
    ASSERT_EQ(aidlReturn, "myname");
    status = stub->sayHello("othername", &aidlReturn);
    ASSERT_TRUE(status.isOk());
    ASSERT_EQ(aidlReturn, "othername");
    ASSERT_EQ(service->clientNames, (std::vector<std::string>{"myname", "othername"}));

    ASDV_shutdownService("IRpcTest/inet-loopback");
}

TEST(CppApi, Call) {
    auto service = createTestService();
    auto success = addService(service, "inet-loopback");
    ASSERT_TRUE(success);

    joinInSeparateThread();

    auto stub = checkService<IRpcTest>("inet-loopback");
    ASSERT_NE(stub, nullptr);

    std::string aidlReturn;
    auto status = stub->sayHello("myname", &aidlReturn);
    ASSERT_TRUE(status.isOk());
    ASSERT_EQ(aidlReturn, "myname");
    status = stub->sayHello("othername", &aidlReturn);
    ASSERT_TRUE(status.isOk());
    ASSERT_EQ(aidlReturn, "othername");
    ASSERT_EQ(service->clientNames, (std::vector<std::string>{"myname", "othername"}));

    shutdownService<IRpcTest>("inet-loopback");
}

TEST(CApi, AddTwice) {
    auto service = createTestService()->asBinder().get();

    auto success = ASDV_addService(service, "IRpcTest/inet-loopback");
    ASSERT_TRUE(success);

    success = ASDV_addService(service, "IRpcTest/inet-loopback");
    ASSERT_TRUE(success);

    ASDV_shutdownService("IRpcTest/inet-loopback");
}

TEST(CApi, FetchNotAvailable) {
    auto stub = ASDV_checkService("IRpcTest/vsock-notavailable");
    ASSERT_EQ(stub, nullptr);
}

TEST(CApi, AddNull) {
    auto service = ndk::SharedRefBase::make<IRpcTestDefault>();
    ASSERT_FAILED_CHECK(ASDV_addService(nullptr, "default"));
    ASSERT_FAILED_CHECK(ASDV_addService(nullptr, nullptr));
    ASSERT_FAILED_CHECK(ASDV_addService(service->asBinder().get(), nullptr));
}

TEST(CppApi, AddNull) {
    ASSERT_FAILED_CHECK(addService<IRpcTest>(nullptr));
    ASSERT_FAILED_CHECK(addService<IRpcTest>(nullptr, {}));
}

TEST(CppApi, AddNotDefined) {
    const auto success = addService(createTestService(), "notdefined");
    ASSERT_FALSE(success);
}

TEST(CppApi, GetNotDefined) {
    auto service = checkService<IRpcTest>("notdefined");
    ASSERT_EQ(service, nullptr);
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
