/*
 * Copyright (C) 2023 Google Inc. All Rights Reserved.
 */

#pragma once

#include <aidl/google/sdv/sd_common/RegistrationToken.h>
#include <aidl/google/sdv/sd_common/ServiceIdentity.h>
#include <libsdvrpc/libsdvrpc.h>

namespace android::sdv::rpc {

std::unique_ptr<ASDV_ServiceIdentity, decltype(&ASDV_ServiceIdentity_destroy)> toNdk(
        const ::aidl::google::sdv::sd_common::ServiceIdentity& aidlIdentity);

std::unique_ptr<ASDV_RegistrationToken, decltype(&ASDV_RegistrationToken_destroy)> toNdk(
        const ::aidl::google::sdv::sd_common::RegistrationToken& aidlToken);

class Server {
public:
    ~Server();

    static std::unique_ptr<Server> add(
            ndk::SpAIBinder binder,
            const ::aidl::google::sdv::sd_common::RegistrationToken& aidlToken);

private:
    ASDV_Server* mHandle;

    Server(ASDV_Server* handle);
};

}  // namespace android::sdv::rpc
