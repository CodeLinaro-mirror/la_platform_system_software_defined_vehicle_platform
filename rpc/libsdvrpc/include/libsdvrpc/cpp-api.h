/*
 * Copyright (C) 2023 Google Inc. All Rights Reserved.
 */

// For general details about this library please see libsdvrpc.h.

#pragma once

#include "c-api.h"

#include <android-base/logging.h>
#include <android/binder_auto_utils.h>

namespace android::sdv::rpc {

/**
 * Default name for service instance.
 */
constexpr std::string_view kDefaultServiceName = "default";

/**
 * Publish an SDV service.
 *
 * The caller shouldn't care whether the service will be published locally (through the Service
 * Manager), remotely over vsock (to other VMs) or remotely over TCP/IP (to other hosts). This is
 * defined by deployment configuration.
 *
 * \param service Service to publish.
 * \param instance Service instance name (e.g. "default").
 */
template <typename T>
void addService(std::shared_ptr<T> service, std::string_view instance = kDefaultServiceName) {
    const auto fqin = std::string(T::descriptor) + '/' + std::string(instance);
    CHECK_NE(service, nullptr) << "Can't publish null service for " << fqin;
    ASDV_addService(service->asBinder().get(), fqin.c_str());
}

/**
 * Publish an SDV service and block until it quits.
 *
 * \see addService
 *
 * \param service Service to publish.
 * \param instance Service instance name (e.g. "default").
 */
template <typename T>
void addServiceAndJoin(std::shared_ptr<T> service,
        std::string_view instance = kDefaultServiceName) {
    addService(service, instance);
    ASDV_joinServices();
}

/**
 * Retrieve an existing service, non-blocking.
 *
 * The caller don't need to care whether the service is local or remote. This library looks up its
 * whereabouts internally and just returns a useable interface to the caller.
 *
 * \param instance Service instance name (e.g. "default").
 * \return Service handle.
 */
template <typename T>
std::shared_ptr<T> checkService(std::string_view instance = kDefaultServiceName) {
    const auto fqin = std::string(T::descriptor) + '/' + std::string(instance);
    auto binder = ndk::SpAIBinder(ASDV_checkService(fqin.c_str()));
    return T::fromBinder(binder);
}

}  // namespace android::sdv::rpc
