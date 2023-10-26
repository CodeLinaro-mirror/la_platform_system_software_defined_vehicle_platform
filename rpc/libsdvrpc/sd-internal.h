// Copyright 2023 Google LLC

#pragma once

#include <android/sdv/rpc/IRpcAgent.h>

struct ASDV_RegistrationToken : ::android::sdv::sd::RegistrationToken {};
struct ASDV_ServiceIdentity : ::android::sdv::sd::ServiceIdentity {};

namespace android {

std::ostream& operator<<(std::ostream& out, const sdv::sd::ServiceFqin& fqin);

namespace sdv::sd {

sp<rpc::IRpcAgent> getRpcAgent();

}  // namespace sdv::sd
}  // namespace android
