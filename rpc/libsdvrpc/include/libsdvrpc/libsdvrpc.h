/*
 * Copyright (C) 2023 Google Inc. All Rights Reserved.
 */

#pragma once

#include <android-base/logging.h>
#include <android/binder_auto_utils.h>

#include "ndk.h"

namespace android::sdv::rpc {

constexpr std::string_view kDefaultServiceName = "default";

// TODO: comments

template <typename T>
void addService(std::shared_ptr<T> service, std::string_view instance = kDefaultServiceName) {
    const auto fqin = std::string(T::descriptor) + '/' + std::string(instance);
    CHECK(service) << "Can't publish null service for " << fqin;
    ASDVaddService(service->asBinder().get(), fqin.c_str());
}

template <typename T>
std::shared_ptr<T> getService(std::string_view instance = kDefaultServiceName) {
    const auto fqin = std::string(T::descriptor) + '/' + std::string(instance);
    auto binder = ndk::SpAIBinder(ASDVgetService(fqin.c_str()));
    return T::fromBinder(binder);
}

}  // namespace android::sdv::rpc
