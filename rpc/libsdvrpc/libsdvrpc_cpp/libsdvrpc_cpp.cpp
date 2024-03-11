/*
 * Copyright (C) 2023 Google Inc. All Rights Reserved.
 */

// This include must be first to catch any missing includes inside
// clang-format off
#include <libsdvrpc/libsdvrpc_cpp.h>
// clang-format on

#include <android-base/logging.h>

namespace android::sdv::rpc {

using ::aidl::google::sdv::sd_common::RegistrationToken;
using ::aidl::google::sdv::sd_common::ServiceIdentity;
using ::ndk::SpAIBinder;

std::unique_ptr<ASDV_ServiceIdentity, decltype(&ASDV_ServiceIdentity_destroy)> toNdk(
        const ServiceIdentity& aidlIdentity) {
    return {ASDV_ServiceIdentity_create(aidlIdentity.sid, aidlIdentity.public_key.value.data(),
                                        aidlIdentity.public_key.value.size(),
                                        aidlIdentity.fqin.vm_name.c_str(),
                                        aidlIdentity.fqin.package_name.c_str(),
                                        aidlIdentity.fqin.service_name.c_str(),
                                        aidlIdentity.fqin.instance_name.c_str()),
            ASDV_ServiceIdentity_destroy};
}

std::unique_ptr<ASDV_RegistrationToken, decltype(&ASDV_RegistrationToken_destroy)> toNdk(
        const RegistrationToken& aidlToken) {
    const auto ndkIdentity = toNdk(aidlToken.identity);

    return {ASDV_RegistrationToken_create(ndkIdentity.get(), aidlToken.token.get()),
            ASDV_RegistrationToken_destroy};
}

Server::Server(ASDV_Server* handle) : mHandle(handle) {}
Server::~Server() {
    ASDV_Server_destroy(mHandle);
}

std::unique_ptr<Server> Server::add(SpAIBinder binder, const RegistrationToken& aidlToken) {
    auto serviceHandle = ASDV_addService(binder.get(), toNdk(aidlToken).get());
    if (!serviceHandle) {
        LOG(FATAL) << "Failed to add service";
        return nullptr;
    }

    return std::unique_ptr<Server>(new Server(serviceHandle));
}

}  // namespace android::sdv::rpc
