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

namespace android::sdv::rpc {

static bool gAutoThreadPool = true;

struct Server {
    ARpcServer *rpcServer;
    bool isJoined = false;
};

static std::mutex gServersGuard;
static std::condition_variable gServersCv;
static std::map<std::string, Server> gServers GUARDED_BY(gServersGuard);

extern "C" bool ASDV_addService(AIBinder* service, const char* fqin_cstr) {
    CHECK_NE(fqin_cstr, nullptr) << "Service/instance name is null";
    const std::string fqin(fqin_cstr);
    CHECK_NE(service, nullptr) << "Can't publish null Binder for " << fqin;
    LOG(VERBOSE) << "Publishing service " << fqin << "...";
    std::lock_guard<std::mutex> lock(gServersGuard);

    if (gServers.count(fqin) > 0) {
        LOG(ERROR) << "Server " << fqin << " is already published";
        return false;
    }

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

    gServers[fqin] = {rpcServer};
    return true;
}

extern "C" void ASDV_joinServices() {
    while (true) {
        ARpcServer *rpcServerToJoin = nullptr;
        std::string fqinToJoin;

        {
            std::lock_guard<std::mutex> lock(gServersGuard);
            for (auto& [fqin, server] : gServers) {
                if (server.isJoined) continue;
                rpcServerToJoin = server.rpcServer;
                fqinToJoin = fqin;
                server.isJoined = true;
                break;
            }
        }

        // there is no more servers to join
        if (rpcServerToJoin == nullptr) break;

        LOG(VERBOSE) << "Joining " << fqinToJoin;
        ARpcServer_join(rpcServerToJoin);

        {
            std::lock_guard<std::mutex> lock(gServersGuard);
            auto it = gServers.find(fqinToJoin);
            if (it == gServers.end()) {
                LOG(DEBUG) << fqinToJoin << " was already free'd in other thread";
                continue;
            }
            if (it->second.rpcServer != rpcServerToJoin) {
                LOG(DEBUG) << fqinToJoin << " was already free'd in other thread "
                    << "and replaced by a new service";
                continue;
            }
            gServers.erase(it);
        }
        gServersCv.notify_all();

        ARpcServer_free(rpcServerToJoin);
    }
}

extern "C" void ASDV_shutdownService(const char* fqin_cstr) {
    CHECK_NE(fqin_cstr, nullptr) << "Service/instance name is null";
    const std::string fqin(fqin_cstr);
    LOG(VERBOSE) << "Shutting down " << fqin;

    ARpcServer *rpcServer;
    {
        std::lock_guard<std::mutex> lock(gServersGuard);
        if (gServers.count(fqin) == 0) {
            LOG(WARNING) << "Service " << fqin << " is already shut down or was never brought up";
            return;
        }
        auto& server = gServers[fqin];
        rpcServer = server.rpcServer;
        if (!server.isJoined) {
            LOG(WARNING) << "Can't shut down service " << fqin << " - it's not joined";
            return;
        }

        if (!ARpcServer_shutdown(rpcServer)) {
            LOG(ERROR) << "Can't shut down " << fqin;
            return;
        }
    }

    std::unique_lock<std::mutex> lock(gServersGuard);
    gServersCv.wait(lock, [rpcServer, fqin]{
        auto it = gServers.find(fqin);
        return it == gServers.end()
            || it->second.rpcServer != rpcServer;
    });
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
