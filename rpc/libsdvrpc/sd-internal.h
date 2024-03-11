// Copyright 2023 Google LLC

#pragma once

#include <google/sdv/rpc/IRpcAgent.h>

struct ASDV_RegistrationToken : ::google::sdv::sd_common::RegistrationToken {};
struct ASDV_ServiceIdentity : ::google::sdv::sd_common::ServiceIdentity {};

namespace android {

std::ostream& operator<<(std::ostream& out, const ::google::sdv::sd_common::ServiceFqin& fqin);

namespace sdv::sd {

sp<::google::sdv::rpc::IRpcAgent> getRpcAgent();

}  // namespace sdv::sd
}  // namespace android
