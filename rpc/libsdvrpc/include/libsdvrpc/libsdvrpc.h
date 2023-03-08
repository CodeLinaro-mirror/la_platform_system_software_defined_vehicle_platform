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
 * This is a staging ground for changes to Service Manager, for early use by SDV platform.
 * The main point is to expose APIs to publish and lookup Binder RPC services. This is to be done
 * without user explicitly stating details (such as if the connection should be over Binder IPC or
 * Binder RPC).
 *
 * Eventually (when all the features of this library are pushed upstream), the library is supposed
 * to be just a thin compatibility wrapper over Service Manager.
 */

#pragma once

#ifdef __cplusplus
#  include "cpp-api.h"
#else
#  include "c-api.h"
#endif
