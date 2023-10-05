// Copyright 2023 Google LLC

// A minimal sample that emits Perfetto events in a loop for a few seconds.

#include "perfetto/tracing/tracing.h"
#include "perfetto/tracing/track_event.h"

#include <chrono>
#include <cstdlib>
#include <iostream>
#include <thread>

PERFETTO_DEFINE_CATEGORIES(perfetto::Category("traceable"));

PERFETTO_TRACK_EVENT_STATIC_STORAGE();

void InitializePerfetto() {
    perfetto::TracingInitArgs args;
    args.backends = perfetto::kSystemBackend;
    perfetto::Tracing::Initialize(args);
    perfetto::TrackEvent::Register();
}

int main() {
    InitializePerfetto();

    std::chrono::seconds run_duration(2);
    std::cout << "Running for " << run_duration.count() << " sec" << std::endl;

    auto start_point = std::chrono::system_clock::now();
    while (std::chrono::system_clock::now() - start_point < run_duration) {
        // Event name matters for checks. Make sure to update places that might
        // depend on it when changing.
        TRACE_EVENT("traceable", "SDV tracing integration test: C++ traceable");
        std::this_thread::sleep_for(std::chrono::milliseconds(50));
    }

    perfetto::TrackEvent::Flush();

    return EXIT_SUCCESS;
}
