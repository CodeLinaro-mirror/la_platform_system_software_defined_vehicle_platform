/*
 * Copyright (C) 2023 Google Inc. All Rights Reserved.
 */

#include <libsdvrpc/libsdvrpc.h>

#define ENABLE_RPC_TRANSPORT_SDV 0
#define ENABLE_IPC 0

#include "sd-internal.h"

#include <android-base/logging.h>
#include <android-base/thread_annotations.h>
#include <android/binder_libbinder.h>
#include <binder/IPCThreadState.h>
#include <binder/IServiceManager.h>
#include <binder/RpcServer.h>
#if ENABLE_RPC_TRANSPORT_SDV
#include <binder/RpcTransportSdv.h>
#endif

#include <linux/vm_sockets.h>

#include <map>
#include <thread>

struct ASDV_Server {
    google::sdv::sd_common::ServiceFqin fqin;
    android::sp<android::RpcServer> rpcServer;
};

namespace android::sdv::rpc {

#if ENABLE_IPC
static bool gAutoThreadPool = true;
#endif

#if ENABLE_RPC_TRANSPORT_SDV
// TODO: these should be probably two separate interfaces (for client and server)
class RpcAuthSdvServer : public RpcAuthSdv {
public:
    status_t performClientHandshake(std::string& secret_out) override {
        LOG(FATAL) << "Client handshake not expected in a server";
        secret_out = "noop secret client";
        return OK;
    }

    status_t performServerHandshake(std::string& secret_out) override {
        secret_out = "noop secret server";
        return OK;
    }
};
#endif

extern "C" ASDV_Server* _Nullable ASDV_addService(  //
        AIBinder* _Nonnull ndkService, const ASDV_RegistrationToken* token) {
    auto server = std::make_unique<ASDV_Server>();
    server->fqin = token->identity.fqin;
    CHECK_NE(ndkService, nullptr) << "Can't publish null Binder for " << server->fqin;
    LOG(VERBOSE) << "Publishing service " << server->fqin << "...";

    auto service = AIBinder_toPlatformBinder(ndkService);

    // TODO: support IPC (and potentially vsock) once Service Discovery supports it

#if ENABLE_RPC_TRANSPORT_SDV
    auto rpcAuthSdv = std::make_shared<RpcAuthSdvServer>();
    auto transportFactory = std::make_unique<RpcTransportCtxFactorySdv>(rpcAuthSdv);

    auto rpcServer = RpcServer::make(std::move(transportFactory));
#else
    auto rpcServer = RpcServer::make();
#endif

    os::ParcelFileDescriptor serverFd;
    const auto res = sd::getRpcAgent()->startServer(*token, &serverFd);
    CHECK(res.isOk()) << "Failed to request server socket";

    const auto status = rpcServer->setupRawSocketServer(base::unique_fd(serverFd.release()));
    if (status != OK) {
        LOG(ERROR) << "Failed to set up inet RPC: " << statusToString(status);
        return nullptr;
    }

    rpcServer->setRootObject(service);

    rpcServer->start();
#if ENABLE_IPC
    if (gAutoThreadPool && isBinderIpc) {
        ProcessState::self()->startThreadPool();
    }
#endif

    server->rpcServer = rpcServer;

    return server.release();
}

extern "C" void ASDV_Server_destroy(ASDV_Server* _Nonnull server) __INTRODUCED_IN(35) {
    std::unique_ptr<ASDV_Server> serverPtr(server);
    serverPtr.reset();
}

extern "C" void ASDV_joinServices() {
    // TODO: reevaluate
#if 0
    static bool joinedIpcOnce = false;
    if (!joinedIpcOnce) {
        joinedIpcOnce = true;
        IPCThreadState::self()->joinThreadPool();
    }
#endif
}

extern "C" void ASDV_shutdownService(ASDV_Server* _Nonnull server) {
    CHECK_NE(server, nullptr) << "Server is null";
    LOG(VERBOSE) << "Shutting down " << server->fqin;

    if (!server->rpcServer->shutdown()) {
        LOG(ERROR) << "Can't shut down " << server->fqin;
        return;
    }
    server->rpcServer.clear();
}

#if ENABLE_RPC_TRANSPORT_SDV
class RpcAuthSdvClient : public RpcAuthSdv {
public:
    status_t performClientHandshake(std::string& secret_out) override {
        secret_out = "noop secret client";
        return OK;
    }

    status_t performServerHandshake(std::string& secret_out) override {
        LOG(FATAL) << "Server handshake not expected in a server";
        secret_out = "noop secret server";
        return OK;
    }
};
#endif

extern "C" AIBinder* ASDV_checkService(const ASDV_ServiceIdentity* ndkIdentity) {
    google::sdv::sd_common::ServiceIdentity identity = *ndkIdentity;
    LOG(VERBOSE) << "Looking up service " << identity.fqin << "...";

#if ENABLE_RPC_TRANSPORT_SDV
    auto rpcAuthSdv = std::make_shared<RpcAuthSdvClient>();
    auto transportFactory = std::make_unique<RpcTransportCtxFactorySdv>(rpcAuthSdv);
    auto session = RpcSession::make(std::move(transportFactory));
#else
    auto session = RpcSession::make();
#endif

    session->setMaxIncomingThreads(5);
    ProcessState::self()->startThreadPool();

    const auto status = session->setupPreconnectedClient({}, [identity]() {
        os::ParcelFileDescriptor fd;
        const auto res = sd::getRpcAgent()->connectToServer(identity, &fd);
        if (!res.isOk()) return base::unique_fd();
        return base::unique_fd(fd.release());
    });
    if (status != OK) {
        LOG(ERROR) << "Failed to set up inet RPC client: " << statusToString(status);
        return nullptr;
    }
    auto rootObject = session->getRootObject();
    if (rootObject == nullptr) {
        LOG(ERROR) << "Failed to fetch root object";
        return nullptr;
    }
    return AIBinder_fromPlatformBinder(session->getRootObject());
}

extern "C" void ASDV_registerServiceListeningPort(int listening_port,
                                                  const ASDV_RegistrationToken* token) {
    const auto res = sd::getRpcAgent()->registerServicePort(*token, listening_port);
    CHECK(res.isOk()) << "Failed to register service listening port";
}

extern "C" void ASDV_getServerAddress(const char* _Nonnull address,
                                      const ASDV_ServiceIdentity* ndkIdentity) {
    google::sdv::sd_common::ServiceIdentity identity = *ndkIdentity;
    LOG(VERBOSE) << "Getting server address for service " << identity.fqin << "...";

    std::string _aidl_return;
    const auto res = sd::getRpcAgent()->getServerAddress(identity, &_aidl_return);
    if (!res.isOk()) {
        LOG(ERROR) << "Failed to get server address";
        return;
    }
    LOG(INFO) << "Rpc agent returned server address: " << _aidl_return;
    strcpy(const_cast<char*>(address), _aidl_return.c_str());
}

extern "C" void ASDV_setAutoThreadPool(bool enabled) {
#if !ENABLE_IPC
    (void)enabled;
#else
    CHECK(ProcessState::selfOrNull() == nullptr) << "Thread pool is already started";
    gAutoThreadPool = enabled;
#endif
}

}  // namespace android::sdv::rpc
