/*
 * Copyright (C) 2023 Google Inc. All Rights Reserved.
 */

#include <libsdvrpc/libsdvrpc.h>

#include "srvconfig.h"

#include <android-base/logging.h>
#include <android-base/thread_annotations.h>
#include <android/binder_libbinder.h>
#include <binder/IPCThreadState.h>
#include <binder/IServiceManager.h>
#include <binder/RpcServer.h>

#include <linux/vm_sockets.h>
#include <map>

namespace android::sdv::rpc {

static bool gAutoThreadPool = true;

struct Server {
    sp<RpcServer> rpcServer;
    bool isJoined = false;
};

static std::mutex gServersGuard;
static std::condition_variable gServersCv;
static std::map<std::string, Server> gServers GUARDED_BY(gServersGuard);

static void serverSocketModifier(base::borrowed_fd fd) {
    int opt = 1;

    if (0 != setsockopt(fd.get(), SOL_SOCKET, SO_REUSEADDR, &opt, sizeof(opt))) {
        PLOG(WARNING) << "Could not set SO_REUSEADDR option";
    }

    if (0 != setsockopt(fd.get(), SOL_SOCKET, SO_REUSEPORT, &opt, sizeof(opt))) {
        PLOG(WARNING) << "Could not set SO_REUSEPORT option";
    }
}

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

    sp<RpcServer> rpcServer;
    bool isBinderIpc = false;

    if (auto* localCfg = std::get_if<srvconfig::LocalConfig>(config)) {
        isBinderIpc = true;

        auto sm = defaultServiceManager();
        auto status = sm->addService(String16(fqin_cstr), AIBinder_toPlatformBinder(service));
        if (status != OK) {
            LOG(ERROR) << "Failed to add IPC service: " << statusToString(status);
            return false;
        }
    } else if (auto* inetCfg = std::get_if<srvconfig::InetConfig>(config)) {
        rpcServer = RpcServer::make();
        rpcServer->setServerSocketModifier(serverSocketModifier);

        const auto status = rpcServer->setupInetServer(inetCfg->address.c_str(), inetCfg->port);
        if (status != OK) {
            LOG(ERROR) << "Failed to set up inet RPC: " << statusToString(status);
            return false;
        }

        rpcServer->setRootObject(AIBinder_toPlatformBinder(service));
    } else if (auto* vsockCfg = std::get_if<srvconfig::VsockConfig>(config)) {
        rpcServer = RpcServer::make();
        rpcServer->setServerSocketModifier(serverSocketModifier);

        const auto status = rpcServer->setupVsockServer(VMADDR_CID_ANY, vsockCfg->port);
        if (status != OK) {
            LOG(ERROR) << "Failed to set up vsock RPC: " << statusToString(status);
            return false;
        }

        rpcServer->setRootObject(AIBinder_toPlatformBinder(service));
    } else {
        LOG(FATAL) << "Unexpected config type";
    }
    if (!isBinderIpc && rpcServer == nullptr) {
        LOG(ERROR) << "Failed to start RPC server";
        return false;
    }

    if (gAutoThreadPool && isBinderIpc) {
        ProcessState::self()->startThreadPool();
    }

    // TODO: register with Service Discovery

    if (!isBinderIpc) {
        gServers[fqin] = {rpcServer};
    }
    return true;
}

extern "C" void ASDV_joinServices() {
    while (true) {
        sp<RpcServer> rpcServerToJoin;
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
        rpcServerToJoin->join();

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

        (void)rpcServerToJoin->shutdown();  // this might have been called already
        CHECK_EQ(rpcServerToJoin->getStrongCount(), 1) << "RPC server was supposed to go away here";
    }

    static bool joinedIpcOnce = false;
    if (!joinedIpcOnce) {
        joinedIpcOnce = true;
        IPCThreadState::self()->joinThreadPool();
    }
}

extern "C" void ASDV_shutdownService(const char* fqin_cstr) {
    CHECK_NE(fqin_cstr, nullptr) << "Service/instance name is null";
    const std::string fqin(fqin_cstr);
    LOG(VERBOSE) << "Shutting down " << fqin;

    wp<RpcServer> rpcServer;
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

        if (!server.rpcServer->shutdown()) {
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
    auto session = RpcSession::make();
    if (gAutoThreadPool) {
        session->setMaxIncomingThreads(5);
        ProcessState::self()->startThreadPool();
    }

    // TODO: ask Service Discovery instead
    const auto configMaybe = srvconfig::getServiceConfig(fqin);
    if (!configMaybe.has_value()) {
        LOG(ERROR) << "There's no config for " << fqin;
        return nullptr;
    }
    const auto config = &*configMaybe;

    if (auto* localCfg = std::get_if<srvconfig::LocalConfig>(config)) {
        auto sm = defaultServiceManager();
        auto service = sm->checkService(String16(fqin));
        return AIBinder_fromPlatformBinder(service);
    } else if (auto* inetCfg = std::get_if<srvconfig::InetConfig>(config)) {
        // TODO: why isn't this setupInetClient like ARpcSession_setupVsockClient and others?
        const auto status = session->setupInetClient(inetCfg->address.c_str(), inetCfg->port);
        if (status != OK) {
            LOG(ERROR) << "Failed to set up inet RPC client: " << statusToString(status);
            return nullptr;
        }
        return AIBinder_fromPlatformBinder(session->getRootObject());
    } else if (auto* vsockCfg = std::get_if<srvconfig::VsockConfig>(config)) {
        // TODO: support other hosts than VMADDR_CID_HOST once Cuttlefish does
        const auto status = session->setupVsockClient(VMADDR_CID_HOST, vsockCfg->port);
        if (status != OK) {
            LOG(ERROR) << "Failed to set up vsock client: " << statusToString(status);
            return nullptr;
        }
        return AIBinder_fromPlatformBinder(session->getRootObject());
    } else {
        LOG(FATAL) << "Unexpected config type";
        return nullptr;
    }
}

extern "C" void ASDV_setAutoThreadPool(bool enabled) {
    CHECK(ProcessState::selfOrNull() == nullptr) << "Thread pool is already started";
    gAutoThreadPool = enabled;
}

}  // namespace android::sdv::rpc
