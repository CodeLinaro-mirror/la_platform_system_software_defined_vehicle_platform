/*
 * Copyright (C) 2023 Google Inc. All Rights Reserved.
 */

#include "srvconfig.h"

#include <android-base/logging.h>

namespace android::sdv::rpc::srvconfig {

std::optional<Config> getServiceConfig(std::string_view fqin) {
    // TODO: use non-hardcoded data source, e.g. manifest.xml file or equivalent
    if (fqin == "android.sdv.samples.rpc.IRpcPoc/default") return LocalConfig{};
    if (fqin == "android.sdv.samples.rpc.IRpcPoc/ipc") return LocalConfig{};
    if (fqin == "android.sdv.samples.rpc.IRpcPoc/inet") return InetConfig{"127.0.0.1", 4321};
    if (fqin == "android.sdv.samples.rpc.IRpcPoc/vsock") return VsockConfig{2345};
    if (fqin == "android.sdv.samples.poc.IPocSampleRpc/vsock") return VsockConfig{5678};

    // TODO: figure out a way how to inject test interfaces config
    if (fqin == "IRpcTest/inet-loopback") return InetConfig{"127.0.0.1", 10123};
    if (fqin == "IRpcTest/vsock-notavailable") return VsockConfig{10124};
    return std::nullopt;
}

}  // namespace android::sdv::rpc::srvconfig
