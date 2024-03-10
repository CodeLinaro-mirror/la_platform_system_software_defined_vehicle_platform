/*
 * Copyright (C) 2023 Google Inc. All Rights Reserved.
 */

// This include must be first to catch any missing includes inside
// clang-format off
#include <libsdvsd/libsdvsd.h>
// clang-format on

#include <aidl/google/sdv/sd/IIdentityManager.h>
#include <aidl/google/sdv/sd/IServiceManager.h>
#include <android-base/logging.h>
#include <android/binder_manager.h>

namespace android::sdv::sd {

using ::aidl::google::sdv::sd::IIdentityManager;
using ::aidl::google::sdv::sd::ServiceDefinition;
using ::aidl::google::sdv::sd_common::GenericMetadata;
using ::aidl::google::sdv::sd_common::RegistrationToken;
using ::aidl::google::sdv::sd_common::ServiceFqin;
using ::aidl::google::sdv::sd_common::ServiceIdentity;
using ::ndk::SpAIBinder;

ServiceIdentity::PublicKey gPublicKey;

void setPublicKey(ServiceIdentity::PublicKey key) {
    gPublicKey = key;
}

static std::shared_ptr<::aidl::google::sdv::sd::IServiceManager> getServiceManager() {
    // TODO: cache result

    std::string name = ::aidl::google::sdv::sd::IServiceManager::descriptor;
    name += "/default";
    SpAIBinder serviceManagerBinder(AServiceManager_checkService(name.c_str()));
    auto serviceManager =
            ::aidl::google::sdv::sd::IServiceManager::fromBinder(serviceManagerBinder);
    CHECK(serviceManager != nullptr) << "Can't fetch IServiceManager";

    return serviceManager;
}

static std::shared_ptr<IIdentityManager> getIdentityManager() {
    // TODO: cache result

    std::string name = IIdentityManager::descriptor;
    name += "/default";
    SpAIBinder identityManagerBinder(AServiceManager_checkService(name.c_str()));
    auto identityManager = IIdentityManager::fromBinder(identityManagerBinder);
    CHECK(identityManager != nullptr) << "Can't fetch IIdentityManager";

    return identityManager;
}

ServiceIdentity registerIdentity(ServiceFqin fqin) {
    ServiceIdentity identity;
    auto res = getIdentityManager()->createIdentity(gPublicKey, fqin, &identity);
    CHECK(res.isOk());

    return identity;
}

RegistrationToken registerService(ServiceFqin fqin) {
    registerIdentity(fqin);

    ServiceDefinition::TypedMetadata metadata = {
            1,  // version
    };
    GenericMetadata appMetadata = {};

    RegistrationToken token;
    auto res = getServiceManager()->registerService(metadata, appMetadata, &token);
    CHECK(res.isOk()) << "Couldn't register service with SD";

    return token;
}

ServiceIdentity findService(ServiceFqin fqin) {
    std::vector<ServiceDefinition> services;
    getServiceManager()->listServices(  //
            fqin.vm_name.size() ? std::make_optional(fqin.vm_name) : std::nullopt,
            fqin.package_name, fqin.service_name, fqin.instance_name, &services);
    CHECK(services.size() >= 1) << "Couldn't find any services to connect to";
    return services[0].identity;
}

void registerServiceListeningPort(::aidl::google::sdv::sd_common::ServiceFqin fqin,
                                  int listeningPort) {
    const auto token = sdv::sd::registerService(fqin);
    ASDV_registerServiceListeningPort(listeningPort, rpc::toNdk(token).get());
}

std::string getServerAddress(::aidl::google::sdv::sd_common::ServiceFqin fqin) {
    const auto serviceIdentity = findService(fqin);
    // Need to reserve the address string because it is passed as a const char* via a
    // C-interface and copied to in libsdvrpc.
    std::string address;
    address.reserve(20);
    ASDV_getServerAddress(address.data(), rpc::toNdk(serviceIdentity).get());
    return address;
}

}  // namespace android::sdv::sd
