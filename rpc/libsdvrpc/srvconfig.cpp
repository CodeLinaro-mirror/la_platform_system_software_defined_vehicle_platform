/*
 * Copyright (C) 2023 Google Inc. All Rights Reserved.
 */

#include "srvconfig.h"

#include <android-base/logging.h>
#include <libsdvdeploymentcfg/libsdvdeploymentcfg.h>

namespace android::sdv::rpc::srvconfig {

std::optional<Config> getServiceConfig(std::string_view fqin) {

    auto config = android::sdv::deploymentcfg::getServiceConfig(fqin);
    if (config.has_value()) {
        return VsockConfig{config->port};
    }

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
