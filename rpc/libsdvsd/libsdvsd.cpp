/*
 * Copyright (C) 2023 Google Inc. All Rights Reserved.
 */

// This include must be first to catch any missing includes inside
// clang-format off
#include <libsdvsd/libsdvsd.h>
// clang-format on

#include <aidl/android/sdv/sd/IIdentityManager.h>
#include <aidl/android/sdv/sd/IServiceManager.h>
#include <android-base/logging.h>
#include <android/binder_manager.h>

namespace android::sdv::sd {

using ::aidl::android::sdv::sd::GenericMetadata;
using ::aidl::android::sdv::sd::IIdentityManager;
using ::aidl::android::sdv::sd::RegistrationToken;
using ::aidl::android::sdv::sd::ServiceDefinition;
using ::aidl::android::sdv::sd::ServiceFqin;
using ::aidl::android::sdv::sd::ServiceIdentity;
using ::ndk::SpAIBinder;

ServiceIdentity::PublicKey gPublicKey;

void setPublicKey(ServiceIdentity::PublicKey key) {
    gPublicKey = key;
}

static std::shared_ptr<::aidl::android::sdv::sd::IServiceManager> getServiceManager() {
    // TODO: cache result

    SpAIBinder serviceManagerBinder(
            AServiceManager_checkService(::aidl::android::sdv::sd::IServiceManager::descriptor));
    auto serviceManager =
            ::aidl::android::sdv::sd::IServiceManager::fromBinder(serviceManagerBinder);
    CHECK(serviceManager != nullptr) << "Can't fetch IServiceManager";

    return serviceManager;
}

static std::shared_ptr<IIdentityManager> getIdentityManager() {
    // TODO: cache result

    SpAIBinder identityManagerBinder(AServiceManager_checkService(IIdentityManager::descriptor));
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
    CHECK(services.size() >= 1) << "Couldn't find any services to conntect to";
    return services[0].identity;
}

}  // namespace android::sdv::sd
