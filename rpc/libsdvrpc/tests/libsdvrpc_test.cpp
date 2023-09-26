/*
 * Copyright (C) 2023 Google Inc. All Rights Reserved.
 */

// This include must be first to catch any missing includes inside
// clang-format off
#include <libsdvrpc/libsdvrpc.h>
// clang-format on

#include <aidl/BnRpcTest.h>
#include <aidl/android/sdv/sd/IIdentityManager.h>
#include <aidl/android/sdv/sd/IServiceManager.h>
#include <android-base/logging.h>
#include <android/binder_manager.h>
#include <android/binder_process.h>
#include <gtest/gtest.h>

#include <thread>

namespace android::sdv::rpc::test {

using namespace std::chrono_literals;
using ::aidl::IRpcTest;
using ::aidl::IRpcTestDefault;
using ::aidl::android::sdv::sd::GenericMetadata;
using ::aidl::android::sdv::sd::IIdentityManager;
using ::aidl::android::sdv::sd::RegistrationToken;
using ::aidl::android::sdv::sd::ServiceDefinition;
using ::aidl::android::sdv::sd::ServiceFqin;
using ::aidl::android::sdv::sd::ServiceIdentity;
using ::ndk::ScopedAStatus;
using ::ndk::SpAIBinder;

#define ASSERT_FAILED_CHECK(statement) \
    ASSERT_EXIT(statement, ::testing::KilledBySignal(SIGABRT), "")

#if defined(__clang__)
// We want to make sure library doesn't misbehave on null input
#pragma clang diagnostic ignored "-Wnonnull"
#endif

// TODO: move to some support library, maybe?

static std::shared_ptr<IIdentityManager> getIdentityManager() {
    SpAIBinder identityManagerBinder(AServiceManager_checkService(IIdentityManager::descriptor));
    auto identityManager = IIdentityManager::fromBinder(identityManagerBinder);
    CHECK(identityManager != nullptr) << "Can't fetch IIdentityManager";

    return identityManager;
}

static ServiceIdentity registerIdentity(ServiceFqin fqin, ServiceIdentity::PublicKey pubkey) {
    ServiceIdentity identity;
    auto res = getIdentityManager()->createIdentity(pubkey, fqin, &identity);
    CHECK(res.isOk());

    return identity;
}

static std::shared_ptr<::aidl::android::sdv::sd::IServiceManager> getServiceManager() {
    SpAIBinder serviceManagerBinder(
            AServiceManager_checkService(::aidl::android::sdv::sd::IServiceManager::descriptor));
    auto serviceManager =
            ::aidl::android::sdv::sd::IServiceManager::fromBinder(serviceManagerBinder);
    CHECK(serviceManager != nullptr) << "Can't fetch IServiceManager";

    return serviceManager;
}

static RegistrationToken registerService() {
    ServiceDefinition::TypedMetadata metadata = {
            1,  // version
    };
    GenericMetadata appMetadata = {};

    RegistrationToken token;
    auto res = getServiceManager()->registerService(metadata, appMetadata, &token);
    CHECK(res.isOk());

    return token;
}

static std::unique_ptr<ASDV_ServiceIdentity, decltype(&ASDV_ServiceIdentity_destroy)> toNdk(
        const ServiceIdentity& aidlIdentity) {
    return {ASDV_ServiceIdentity_create(aidlIdentity.sid, aidlIdentity.public_key.value.data(),
                                        aidlIdentity.public_key.value.size(),
                                        aidlIdentity.fqin.vm_name.c_str(),
                                        aidlIdentity.fqin.package_name.c_str(),
                                        aidlIdentity.fqin.service_name.c_str(),
                                        aidlIdentity.fqin.instance_name.c_str()),
            ASDV_ServiceIdentity_destroy};
}

static std::unique_ptr<ASDV_RegistrationToken, decltype(&ASDV_RegistrationToken_destroy)> toNdk(
        const RegistrationToken& aidlToken) {
    const auto ndkIdentity = toNdk(aidlToken.identity);

    return {ASDV_RegistrationToken_create(ndkIdentity.get(), aidlToken.token.get()),
            ASDV_RegistrationToken_destroy};
}

// TODO END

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
#if 0
    std::mutex mut;
    std::condition_variable cv;
    std::unique_lock<std::mutex> lock(mut);

    std::thread([&mut, &cv]() {
        {
            std::unique_lock<std::mutex> lock(mut);
        }
        cv.notify_one();

        ASDV_joinServices();
    }).detach();

    cv.wait(lock);

    /* Race condition between notify_one and entering ASDV_joinServices.
     * Local experiments show 2ms should be enough on *my* machine under heavy stress.
     */
    std::this_thread::sleep_for(5ms);
#endif
}

class TestBase : public testing::Test {
private:
    std::string name() const {
        const auto info = ::testing::UnitTest::GetInstance()->current_test_info();
        return info->test_case_name() + std::string("#") + info->name();
    }

public:
    void SetUp() override { LOG(INFO) << "Test starts: " << name(); }

    void TearDown() override {
        LOG(INFO) << "Test finished: " << name();
        joinInSeparateThread();
        // ASDV_shutdownService("IRpcTest/inet-loopback");
    }
};
class CApi : public TestBase {};
// class CppApi : public TestBase {};

static bool addService(std::shared_ptr<IRpcTest> service, std::string_view instanceName) {
    ServiceFqin fqin = {
            "instance1",                                         // vm_name
            "com.android.software_defined_vehicle.testservice",  // package_name
            "ITestService",                                      // service_name
            std::string(instanceName),                           // instance_name
    };

    auto identity = registerIdentity(fqin, {"TEST-SERVER-7890123456789012345"});
    auto token = registerService();

    if (!ASDV_addService(service->asBinder().get(), toNdk(token).get())) {
        LOG(FATAL) << "Failed to add service";
    }

    return true;
}

static std::shared_ptr<IRpcTest> checkService(std::string_view instanceName) {
    ServiceFqin selfFqin = {
            "instance1",                                         // vm_name
            "com.android.software_defined_vehicle.testservice",  // package_name
            "TestClient",                                        // service_name
            "default",                                           // instance_name
    };

    auto selfIdentity = registerIdentity(selfFqin, {"TEST-CLIENT-7890123456789012345"});

    std::vector<ServiceDefinition> services;
    getServiceManager()
            ->listServices(std::nullopt,                                        // vm_name
                           "com.android.software_defined_vehicle.testservice",  // package_name
                           "ITestService",                                      // service_name
                           std::string(instanceName),                           // instance_name
                           &services);
    CHECK(services.size() >= 1) << "Couldn't find any services to conntect to";
    auto selectedIdentity = services[0].identity;

    auto binder = SpAIBinder(ASDV_checkService(toNdk(selectedIdentity).get()));
    return IRpcTest::fromBinder(binder);
}

TEST_F(CApi, Call) {
    auto service = createTestService();
    auto success = addService(service, "inet-loopback");
    ASSERT_TRUE(success);

    joinInSeparateThread();

    auto stub = checkService("inet-loopback");
    ASSERT_NE(stub, nullptr);

    std::string aidlReturn;
    auto status = stub->sayHello("myname", &aidlReturn);
    ASSERT_TRUE(status.isOk());
    ASSERT_EQ(aidlReturn, "myname");
    status = stub->sayHello("othername", &aidlReturn);
    ASSERT_TRUE(status.isOk());
    ASSERT_EQ(aidlReturn, "othername");
    ASSERT_EQ(service->clientNames, (std::vector<std::string>{"myname", "othername"}));

    //    ASDV_shutdownService("IRpcTest/inet-loopback");
}

#if 0
TEST_F(CppApi, Call) {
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

TEST_F(CppApi, CallIpc) {
    auto service = createTestService();
    auto success = addService(service, "ipc-loopback");
    ASSERT_TRUE(success);

    joinInSeparateThread();

    auto stub = checkService<IRpcTest>("ipc-loopback");
    ASSERT_NE(stub, nullptr);

    std::string aidlReturn;
    auto status = stub->sayHello("myname", &aidlReturn);
    ASSERT_TRUE(status.isOk());
    ASSERT_EQ(aidlReturn, "myname");
    status = stub->sayHello("othername", &aidlReturn);
    ASSERT_TRUE(status.isOk());
    ASSERT_EQ(aidlReturn, "othername");
    ASSERT_EQ(service->clientNames, (std::vector<std::string>{"myname", "othername"}));
}

#if 0
TEST_F(CApi, AddTwice) {
    auto service = createTestService();

    auto success = ASDV_addService(service->asBinder().get(), "IRpcTest/inet-loopback");
    ASSERT_TRUE(success);

    success = ASDV_addService(service->asBinder().get(), "IRpcTest/inet-loopback");
    ASSERT_FALSE(success);

    joinInSeparateThread();
    ASDV_shutdownService("IRpcTest/inet-loopback");

    success = ASDV_addService(service->asBinder().get(), "IRpcTest/inet-loopback");
    ASSERT_TRUE(success);
}
#endif

TEST_F(CppApi, AddRemoveLoop) {
    for (int i = 1; i <= 1000; i++) {
        LOG(INFO) << "AddRemoveLoop: attempt " << i;

        auto service = createTestService();
        auto success = addService(service, "inet-loopback");
        ASSERT_TRUE(success);

        joinInSeparateThread();
        shutdownService<IRpcTest>("inet-loopback");
    }
}

TEST_F(CApi, FetchNotAvailable) {
    auto stub = ASDV_checkService("IRpcTest/vsock-notavailable");
    ASSERT_EQ(stub, nullptr);
}

TEST_F(CApi, AddNull) {
    auto service = ndk::SharedRefBase::make<IRpcTestDefault>();
    ASSERT_FAILED_CHECK(ASDV_addService(nullptr, "default"));
    ASSERT_FAILED_CHECK(ASDV_addService(nullptr, nullptr));
    ASSERT_FAILED_CHECK(ASDV_addService(service->asBinder().get(), nullptr));
}

TEST_F(CppApi, AddNull) {
    ASSERT_FAILED_CHECK(addService<IRpcTest>(nullptr));
    ASSERT_FAILED_CHECK(addService<IRpcTest>(nullptr, {}));
}

TEST_F(CppApi, AddNotDefined) {
    const auto success = addService(createTestService(), "notdefined");
    ASSERT_FALSE(success);
}

TEST_F(CppApi, GetNotDefined) {
    auto service = checkService<IRpcTest>("notdefined");
    ASSERT_EQ(service, nullptr);
}

TEST_F(CApi, GetNull) {
    ASSERT_FAILED_CHECK(ASDV_checkService(nullptr));
}
#endif

#if 0
TEST_F(CApi, ThreadPoolSettingsFail) {
    ABinderProcess_startThreadPool();
    ASSERT_FAILED_CHECK(ASDV_setAutoThreadPool(false));
}
#endif

extern "C" int main(int argc, char** argv) {
    base::SetDefaultTag("rpc-test");
    base::SetMinimumLogSeverity(base::VERBOSE);
    ::testing::InitGoogleTest(&argc, argv);
    return RUN_ALL_TESTS();
}

}  // namespace android::sdv::rpc::test
