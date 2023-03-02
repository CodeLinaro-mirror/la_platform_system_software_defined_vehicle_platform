/*
 * Copyright (C) 2023 Google Inc. All Rights Reserved.
 */

#include <libsdvrpc/libsdvrpc.h>

#include "srvconfig.h"

#include <android-base/logging.h>
#include <android/binder_process.h>
#include <binder_rpc_unstable.hpp>

#include <linux/vm_sockets.h>

namespace android::sdv::rpc {

static bool gAutoThreadPool = true;

extern "C" void ASDVaddService(AIBinder* service, const char* fqin) {
    LOG(VERBOSE) << "Publishing service " << fqin << "...";

    const auto configMaybe = srvconfig::getServiceConfig(fqin);
    CHECK(configMaybe.has_value()) << "Unknown service: " << fqin;
    const auto& config = &*configMaybe;

    // TODO: why isn't there SpARpcServer?
    ARpcServer *rpcServer = nullptr;

    if (auto* localCfg = std::get_if<srvconfig::LocalConfig>(config)) {
        UNIMPLEMENTED(FATAL) << "LocalConfig";
    } else if (auto* inetCfg = std::get_if<srvconfig::InetConfig>(config)) {
        rpcServer = ARpcServer_newInet(service, inetCfg->address.c_str(), inetCfg->port);
    } else if (auto* vsockCfg = std::get_if<srvconfig::VsockConfig>(config)) {
        rpcServer = ARpcServer_newVsock(service, VMADDR_CID_ANY, vsockCfg->port);
    } else {
        LOG(FATAL) << "Unexpected config type";
        return;
    }
    CHECK(rpcServer) << "Failed to start RPC server";

    if (gAutoThreadPool) {
        ABinderProcess_startThreadPool();
    }

    // TODO: register with NASCAR

    ARpcServer_join(rpcServer);
}

extern "C" AIBinder* ASDVgetService(const char* fqin) {
    LOG(VERBOSE) << "Looking up service " << fqin << "...";
    auto session = ARpcSession_new();
    if (gAutoThreadPool) {
        ARpcSession_setMaxIncomingThreads(session, 5);
        ABinderProcess_startThreadPool();
    }

    // TODO: ask NASCAR instead
    const auto configMaybe = srvconfig::getServiceConfig(fqin);
    CHECK(configMaybe.has_value()) << "Unknown service: " << fqin;
    const auto config = &*configMaybe;

    if (auto* localCfg = std::get_if<srvconfig::LocalConfig>(config)) {
        UNIMPLEMENTED(FATAL) << "LocalConfig";
        return nullptr;
    } else if (auto* inetCfg = std::get_if<srvconfig::InetConfig>(config)) {
        // TODO: why isn't this setupInetClient like ARpcSession_setupVsockClient and others?
        return ARpcSession_setupInet(session, inetCfg->address.c_str(), inetCfg->port);
    } else if (auto* vsockCfg = std::get_if<srvconfig::VsockConfig>(config)) {
        // TODO: support other hosts than VMADDR_CID_HOST once Cuttlefish does
        return ARpcSession_setupVsockClient(session, VMADDR_CID_HOST, vsockCfg->port);
    } else {
        LOG(FATAL) << "Unexpected config type";
        return nullptr;
    }
}

extern "C" void ASDVsetAutoThreadPool(bool enabled) {
    gAutoThreadPool = enabled;
}

}  // namespace android::sdv::rpc
