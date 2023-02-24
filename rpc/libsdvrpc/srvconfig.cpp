/*
 * Copyright (C) 2023 Google Inc. All Rights Reserved.
 */

#include "srvconfig.h"

#include <android-base/logging.h>

namespace android::sdv::rpc::srvconfig {

Config getServiceConfig(std::string_view fqin) {
    // TODO: use non-hardcoded data source, e.g. manifest.xml file or equivalent
    if (fqin == "android.sdv.samples.rpc.IRpcPoc/default") return LocalConfig{};
    if (fqin == "android.sdv.samples.rpc.IRpcPoc/ipc") return LocalConfig{};
    if (fqin == "android.sdv.samples.rpc.IRpcPoc/inet") return InetConfig{"127.0.0.1", 4321};
    if (fqin == "android.sdv.samples.rpc.IRpcPoc/vsock") return VsockConfig{2, 2345};
    LOG(FATAL) << "Unknown service: " << fqin;
    return {};
}

}  // namespace android::sdv::rpc::srvconfig
