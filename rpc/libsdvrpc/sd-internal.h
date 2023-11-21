// Copyright 2023 Google LLC

#pragma once

#include <google/sdv/rpc/IRpcAgent.h>

struct ASDV_RegistrationToken : ::google::sdv::sd::RegistrationToken {};
struct ASDV_ServiceIdentity : ::google::sdv::sd::ServiceIdentity {};

namespace android {

std::ostream& operator<<(std::ostream& out, const ::google::sdv::sd::ServiceFqin& fqin);

namespace sdv::sd {

sp<::google::sdv::rpc::IRpcAgent> getRpcAgent();

}  // namespace sdv::sd
}  // namespace android
