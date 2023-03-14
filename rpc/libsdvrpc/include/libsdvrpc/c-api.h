/*
 * Copyright (C) 2023 Google Inc. All Rights Reserved.
 */

// For general details about this library please see libsdvrpc.h.

#pragma once

#include <android/binder_ibinder.h>

__BEGIN_DECLS

/**
 * Publish an SDV service and block until it quits.
 *
 * The caller is responsible for eventually calling ASDV_joinServices (once for all services added
 * since the last ASDV_joinServices call).
 *
 * Calling this function with the same fqin twice is not recommended, but expected to succeed.
 * Doing this will replace the old one in service registry, causing the old service to not accept
 * new clients.
 *
 * Introduced in API level 35.
 *
 * \see android::sdv::rpc::addService
 *
 * \param service Service to publish.
 * \param fqin Fully qualified instance name: service descriptor and instance name
 *        (e.g. "com.domain.IServiceName/default").
 * \return true if succeeded, false if:
 *         - a given service (and its instance name) is not declared in the deployment config
 *           (a global configuration stating where and how services should be published; equivalent
 *           of manifest.xml).
 *         - service fails to get published with Service Manager
 *         - RPC Server fails to start
 */
bool ASDV_addService(AIBinder* _Nonnull service, const char* _Nonnull fqin) __INTRODUCED_IN(35);

/**
 * Blocks until all SDV services published with ASDV_addService quit, then releases their resources.
 *
 * This function is thread safe and may be called multiple times.
 *
 * Introduced in API level 35.
 */
void ASDV_joinServices() __INTRODUCED_IN(35);

/**
 * Shutdown SDV service.
 *
 * This is an optional call that may be made from a thread different than ASDV_joinServices to stop
 * currently running SDV service.
 *
 * Calling it twice (or for a service that's not running) is safe and has no effect.
 *
 * \param fqin Fully qualified instance name: service descriptor and instance name
 *        (e.g. "com.domain.IServiceName/default").
 */
void ASDV_shutdownService(const char* _Nonnull fqin) __INTRODUCED_IN(35);

/**
 * Retrieve an existing service, non-blocking.
 *
 * Introduced in API level 35.
 *
 * \see android::sdv::rpc::checkService
 *
 * \param instance Service instance name (e.g. "default").
 * \return binder with one reference count of ownership given to the client. The caller is
 *         responsible for calling AIBinder_decStrong on it or wrapping into ndk::SpAIBinder.
 *         null if:
 *         - a given service (and its instance name) is not declared in the deployment config.
 *         - the service is not present locally or not reachable remotely
 */
AIBinder* _Nullable ASDV_checkService(const char* _Nonnull fqin) __INTRODUCED_IN(35);

/**
 * Enable or disable automatic thread pool.
 *
 * Automatic thread pools are enabled by default.
 *
 * Use this in order to set custom thread pool settings (e.g. max incoming threads). This will
 * require starting the thread pool manually.
 *
 * This function has to be called before the thread pool is started, ideally early in the main
 * function. Calling it after the thread pool is started will result with process abort.
 *
 * Introduced in API level 35.
 *
 * \param enabled True for automatic thread pool, false for manual.
 */
void ASDV_setAutoThreadPool(bool enabled) __INTRODUCED_IN(35);

__END_DECLS
