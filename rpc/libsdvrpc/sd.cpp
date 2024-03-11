/*
 * Copyright (C) 2023 Google Inc. All Rights Reserved.
 */

#include "sd-internal.h"

#include <android-base/logging.h>
#include <android-base/thread_annotations.h>
#include <android/binder_libbinder.h>
#include <binder/IServiceManager.h>
#include <google/sdv/sd_common/RegistrationToken.h>
#include <libsdvrpc/sd.h>

namespace android {

std::ostream& operator<<(std::ostream& out, const ::google::sdv::sd_common::ServiceFqin& fqin) {
    return out << fqin.vm_name << ':' << fqin.package_name << '.' << fqin.service_name << '/'
               << fqin.instance_name;
}

namespace sdv::sd {

using ::ndk::SpAIBinder;

extern "C" ASDV_RegistrationToken* ASDV_RegistrationToken_create(
        const ASDV_ServiceIdentity* _Nonnull id, AIBinder* _Nonnull token) {
    auto regToken = std::make_unique<ASDV_RegistrationToken>();
    regToken->identity = *id;
    regToken->token = AIBinder_toPlatformBinder(token);
    return regToken.release();
}

extern "C" void ASDV_RegistrationToken_destroy(ASDV_RegistrationToken* regToken) {
    regToken->token->incStrong(regToken);  // TODO: why?
    delete regToken;
}

extern "C" ASDV_ServiceIdentity* ASDV_ServiceIdentity_create(  //
        int64_t sid, const uint8_t* _Nonnull key, size_t key_len, const char* vm_name,
        const char* package_name, const char* service_name, const char* instance_name) {
    auto identity = std::make_unique<ASDV_ServiceIdentity>();
    identity->sid = sid;

    auto& idKey = identity->public_key.value;
    if (key_len > idKey.max_size()) {
        key_len = idKey.max_size();
        LOG(WARNING) << "Identity public key max size exceeded, clipping";
    }
    std::copy(key, key + key_len, idKey.begin());

    identity->fqin.vm_name = vm_name;
    identity->fqin.package_name = package_name;
    identity->fqin.service_name = service_name;
    identity->fqin.instance_name = instance_name;

    return identity.release();
}

extern "C" void ASDV_ServiceIdentity_destroy(ASDV_ServiceIdentity* identity) {
    delete identity;
}

sp<::google::sdv::rpc::IRpcAgent> getRpcAgent() {
    static std::mutex gRpcAgentGuard;
    static sp<::google::sdv::rpc::IRpcAgent> gRpcAgent GUARDED_BY(gRpcAgentGuard);

    if (gRpcAgent) return gRpcAgent;
    std::lock_guard<std::mutex> lock(gRpcAgentGuard);
    if (gRpcAgent) return gRpcAgent;

    // TODO: IRpcAgent is not properly registered with Service Manager - it's missing instance name
    // and is not declared in vintf (should be accessed through waitForDeclaredService).
    const auto instance = ::google::sdv::rpc::IRpcAgent::descriptor + StaticString16(u"/default");
    auto rpcAgent = waitForService<::google::sdv::rpc::IRpcAgent>(instance);
    CHECK(rpcAgent != nullptr) << "Can't fetch IRpcAgent at " << instance;

    return gRpcAgent = rpcAgent;
}

}  // namespace sdv::sd
}  // namespace android
