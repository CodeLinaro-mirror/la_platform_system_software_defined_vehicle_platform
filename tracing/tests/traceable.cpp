/*
 * Copyright (C) 2026 The Android Open Source Project
 *
 * Licensed under the Apache License, Version 2.0 (the "License");
 * you may not use this file except in compliance with the License.
 * You may obtain a copy of the License at
 *
 *     http://www.apache.org/licenses/LICENSE-2.0
 *
 * Unless required by applicable law or agreed to in writing, software
 * distributed under the License is distributed on an "AS IS" BASIS,
 * WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
 * See the License for the specific language governing permissions and
 * limitations under the License.
 */

// A minimal sample that emits Perfetto events in a loop for a few seconds.

#include "perfetto/tracing/tracing.h"
#include "perfetto/tracing/track_event.h"

#include <sdv/tracing_init.h>

#include <chrono>
#include <cstdlib>
#include <iostream>
#include <thread>

PERFETTO_DEFINE_CATEGORIES(perfetto::Category("traceable"));

PERFETTO_TRACK_EVENT_STATIC_STORAGE();

int main() {
    android::sdv::InitPerfettoWithTrackEvents<perfetto::TrackEvent>();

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
