/*
 * Copyright 2023 Google LLC
 */

#include "sdv/tracing_init.h"

#include "perfetto/tracing/tracing.h"

namespace android::sdv {

void InitPerfettoSystemBackend() {
    perfetto::TracingInitArgs args;
    args.backends = perfetto::kSystemBackend;
    perfetto::Tracing::Initialize(args);
}

}  // namespace android::sdv