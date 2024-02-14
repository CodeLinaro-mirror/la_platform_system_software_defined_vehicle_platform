/*
 * Copyright (C) 2023 Google Inc. All Rights Reserved.
 */

#pragma once

#include <aidl/google/sdv/sd/GenericMetadata.h>
#include <aidl/google/sdv/sd/RegistrationToken.h>
#include <libsdvrpc/libsdvrpc.h>
#include <libsdvrpc/libsdvrpc_cpp.h>

namespace android::sdv::sd {

void setPublicKey(::aidl::google::sdv::sd::ServiceIdentity::PublicKey key);

::aidl::google::sdv::sd::ServiceIdentity registerIdentity(
        ::aidl::google::sdv::sd::ServiceFqin fqin);

::aidl::google::sdv::sd::RegistrationToken registerService(
        ::aidl::google::sdv::sd::ServiceFqin fqin);

::aidl::google::sdv::sd::ServiceIdentity findService(::aidl::google::sdv::sd::ServiceFqin fqin);

template <typename T>
std::unique_ptr<rpc::Server> addService(T service, ::aidl::google::sdv::sd::ServiceFqin fqin) {
    const auto token = sdv::sd::registerService(fqin);
    return rpc::Server::add(service->asBinder(), token);
}

template <typename T>
std::shared_ptr<T> checkService(::aidl::google::sdv::sd::ServiceFqin fqin) {
    const auto selectedIdentity = findService(fqin);
    auto binder = ndk::SpAIBinder(ASDV_checkService(rpc::toNdk(selectedIdentity).get()));
    if (binder == nullptr) return nullptr;
    return T::fromBinder(binder);
}

// TODO(b/324506408): Remove this temporary workaround after gRPC supports creating server
// from listen_fd that is already created and bound by RpcAgent.
void registerServiceListeningPort(::aidl::google::sdv::sd::ServiceFqin fqin, int listening_port);

std::string getServerAddress(::aidl::google::sdv::sd::ServiceFqin fqin);

}  // namespace android::sdv::sd
