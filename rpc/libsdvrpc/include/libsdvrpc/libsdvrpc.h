/*
 * Copyright (C) 2023 Google Inc. All Rights Reserved.
 */

/**
 * libsdvrpc -- a Binder / Binder RPC wrapper for use by Software Defined Vehicle services.
 *
 * SDV services are generally Stable AIDL services published either through Binder IPC (Kernel
 * Binder) or Binder RPC. They are exclusive to SDV products. The library is supposed to be used
 * only by Software Defined Vehicle (automotive) products and use by any other products is not
 * officially supported. Passing non-SDV services to this API causes undefined behavior.
 *
 * SDV Service Discovery is a distributed equivalent of Android's Service Manager, for SDV platform.
 * It takes care of registering services, propagating service information to other hosts and looking
 * up services that may be local or remote. libsdvrpc uses some SDV Service Discovery structures
 * (e.g. registration token, service identity descriptor, fully qualified instance name descriptor)
 * to identify or describe services. These structures should be initialized using data coming from
 * SDV Service Discovery daemons or libraries - filling them in by hand causes undefined behavior.
 */

#pragma once

#include <android/binder_ibinder.h>
#include <libsdvrpc/sd.h>

__BEGIN_DECLS

struct ASDV_Server;
typedef struct ASDV_Server ASDV_Server;

/**
 * Publish a SDV service.
 *
 * Calling this function with the same token will fail (though it's not guaranteed to).
 *
 * Introduced in API level 35.
 *
 * \see android::sdv::rpc::addService
 *
 * \param service Service to publish.
 * \param token Registration token received from SDV Service Discovery.
 * \return handle to new service if succeeded - must be destroyed with ASDV_Service_destroy
 *         nullptr if:
 *         - service fails to get published with Service Manager
 *         - RPC Server fails to start
 */
ASDV_Server* _Nullable ASDV_addService(AIBinder* _Nonnull service,
                                       const ASDV_RegistrationToken* _Nonnull token)
        __INTRODUCED_IN(35);

/**
 * Destroy server handle.
 *
 * This only destroys the handle, not the server itself, which carries its own reference count.
 * The server can be in any state before calling this.
 *
 * \param server Server handle. After calling this function it's invalid and must not be used
 *               to call any other functions.
 */
void ASDV_Server_destroy(ASDV_Server* _Nonnull server) __INTRODUCED_IN(35);

/**
 * Shut down SDV service.
 *
 * \param server Service handle.
 */
void ASDV_shutdownService(ASDV_Server* _Nonnull server) __INTRODUCED_IN(35);

/**
 * Retrieve an existing service, non-blocking.
 *
 * Introduced in API level 35.
 *
 * \see android::sdv::rpc::checkService
 *
 * \param identity Service identity, acquired from SDV Service Discovery.
 * \return binder with one reference count of ownership given to the client. The caller is
 *         responsible for calling AIBinder_decStrong on it or wrapping into ndk::SpAIBinder.
 *         null if couldn't fetch the service, e.g.:
 *         - a given service (and its instance name) is not known by SDV Service Discovery
 *         - the service is not present locally or not reachable remotely
 */
AIBinder* _Nullable ASDV_checkService(const ASDV_ServiceIdentity* _Nonnull identity)
        __INTRODUCED_IN(35);

/**
 * Add an SDV service's listening port.
 *
 * Calling this function with the same token will fail (though it's not guaranteed to).
 *
 * Introduced in API level 35.
 *
 * Note: This is a temporary workaround that should be removed and/or deprecated if past API
 * level 35.
 *
 * \param listening_port Service's listening port to be registered with SDV RPC Agent.
 * \param token Registration token received from SDV Service Discovery.
 */
void ASDV_registerServiceListeningPort(int listening_port,
                                       const ASDV_RegistrationToken* _Nonnull token)
        __INTRODUCED_IN(35);

/**
 * Retrieves an existing SDV server service's address and port string.
 *
 * Calling this function with the same token will fail (though it's not guaranteed to).
 *
 * Introduced in API level 35.
 *
 * Note: This is a temporary workaround that should be removed and/or deprecated if past API
 * level 35.
 *
 * \param address Server service's address will be retrieved here.
 * \param identity Service identity, acquired from SDV Service Discovery.
 */
void ASDV_getServerAddress(const char* _Nonnull address,
                           const ASDV_ServiceIdentity* _Nonnull identity) __INTRODUCED_IN(35);

__END_DECLS
