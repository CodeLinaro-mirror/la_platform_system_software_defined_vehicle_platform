/*
 * Copyright (C) 2023 Google Inc. All Rights Reserved.
 */

#include <libsdvrpc/libsdvrpc.h>

#include "srvconfig.h"

#include <android-base/logging.h>
#include <android-base/thread_annotations.h>
#include <android/binder_process.h>
#include <binder_rpc_unstable.hpp>

#include <linux/vm_sockets.h>
#include <map>
#include <vector>

namespace android::sdv::rpc {

static bool gAutoThreadPool = true;

static std::mutex gPendingServersGuard;
static std::vector<ARpcServer*> gPendingServers GUARDED_BY(gPendingServersGuard);

static std::mutex gRunningServersGuard;
static std::map<std::string, ARpcServer*> gRunningServers GUARDED_BY(gRunningServersGuard);

extern "C" bool ASDV_addService(AIBinder* service, const char* fqin) {
    CHECK_NE(fqin, nullptr) << "Service/instance name is null";
    CHECK_NE(service, nullptr) << "Can't publish null Binder for " << fqin;
    LOG(VERBOSE) << "Publishing service " << fqin << "...";

    const auto configMaybe = srvconfig::getServiceConfig(fqin);
    if (!configMaybe.has_value()) {
        LOG(ERROR) << "There's no config for " << fqin;
        return false;
    }
    const auto config = &*configMaybe;

    // TODO: why isn't there SpARpcServer?
    ARpcServer *rpcServer = nullptr;
    bool isBinderIpc = false;

    if (auto* localCfg = std::get_if<srvconfig::LocalConfig>(config)) {
        isBinderIpc = true;
        UNIMPLEMENTED(FATAL) << "LocalConfig";
    } else if (auto* inetCfg = std::get_if<srvconfig::InetConfig>(config)) {
        rpcServer = ARpcServer_newInet(service, inetCfg->address.c_str(), inetCfg->port);
    } else if (auto* vsockCfg = std::get_if<srvconfig::VsockConfig>(config)) {
        rpcServer = ARpcServer_newVsock(service, VMADDR_CID_ANY, vsockCfg->port);
    } else {
        LOG(FATAL) << "Unexpected config type";
    }
    if (rpcServer == nullptr) {
        LOG(ERROR) << "Failed to start RPC server";
        return false;
    }

    if (gAutoThreadPool && isBinderIpc) {
        ABinderProcess_startThreadPool();
    }

    // TODO: register with NASCAR

    {
        std::lock_guard<std::mutex> lock(gPendingServersGuard);
        gPendingServers.push_back(rpcServer);
    }
    return true;
}

extern "C" void ASDV_joinServices() {
    decltype(gPendingServers) servers;
    {
        std::lock_guard<std::mutex> lock(gPendingServersGuard);
        gPendingServers.swap(servers);
    }

    for (auto& server : servers) {
        // TODO: pass fqin
        // TODO: handle potential existing server
        {
            std::lock_guard<std::mutex> lock(gRunningServersGuard);
            gRunningServers.emplace("", server);
        }
        ARpcServer_join(server);
    }
    for (auto& server : servers) {
        ARpcServer_free(server);
    }
}

extern "C" void ASDV_shutdownService(const char* fqin) {
    std::lock_guard<std::mutex> lock(gRunningServersGuard);
    // TODO: use fqin
    auto it = gRunningServers.find("");
    if (it == gRunningServers.end()) return;

    if (!ARpcServer_shutdown(it->second)) {
        LOG(ERROR) << "Can't shut down " << fqin;
    }
    gRunningServers.erase(it);
}

extern "C" AIBinder* ASDV_checkService(const char* fqin) {
    CHECK_NE(fqin, nullptr) << "Service/instance name is null";
    LOG(VERBOSE) << "Looking up service " << fqin << "...";
    auto session = ARpcSession_new();
    if (gAutoThreadPool) {
        ARpcSession_setMaxIncomingThreads(session, 5);
        ABinderProcess_startThreadPool();
    }

    // TODO: ask NASCAR instead
    const auto configMaybe = srvconfig::getServiceConfig(fqin);
    if (!configMaybe.has_value()) {
        LOG(ERROR) << "There's no config for " << fqin;
        return nullptr;
    }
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

extern "C" void ASDV_setAutoThreadPool(bool enabled) {
    CHECK(!ABinderProcess_isThreadPoolStarted()) << "Thread pool is already started";
    gAutoThreadPool = enabled;
}

}  // namespace android::sdv::rpc
