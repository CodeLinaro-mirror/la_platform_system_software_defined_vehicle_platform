/*
 * Copyright (C) 2023 Google Inc. All Rights Reserved.
 */

#pragma once

#include <aidl/android/sdv/sd/GenericMetadata.h>
#include <aidl/android/sdv/sd/RegistrationToken.h>
#include <libsdvrpc/libsdvrpc.h>
#include <libsdvrpc/libsdvrpc_cpp.h>

namespace android::sdv::sd {

void setPublicKey(::aidl::android::sdv::sd::ServiceIdentity::PublicKey key);

::aidl::android::sdv::sd::ServiceIdentity registerIdentity(
        ::aidl::android::sdv::sd::ServiceFqin fqin);

::aidl::android::sdv::sd::RegistrationToken registerService(
        ::aidl::android::sdv::sd::ServiceFqin fqin);

::aidl::android::sdv::sd::ServiceIdentity findService(::aidl::android::sdv::sd::ServiceFqin fqin);

template <typename T>
std::unique_ptr<rpc::Server> addService(T service, ::aidl::android::sdv::sd::ServiceFqin fqin) {
    const auto token = sdv::sd::registerService(fqin);
    return rpc::Server::add(service->asBinder(), token);
}

template <typename T>
std::shared_ptr<T> checkService(::aidl::android::sdv::sd::ServiceFqin fqin) {
    const auto selectedIdentity = findService(fqin);
    auto binder = ndk::SpAIBinder(ASDV_checkService(rpc::toNdk(selectedIdentity).get()));
    if (binder == nullptr) return nullptr;
    return T::fromBinder(binder);
}

}  // namespace android::sdv::sd
