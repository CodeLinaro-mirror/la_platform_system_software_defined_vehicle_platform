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

#pragma once

namespace android::sdv {

// Initializes Perfetto tracing in system-wide mode.
// Using the system backend allows us to trace app events together with other processes and
// system-wide info. To do that, the app connects to a system tracing daemon called traced.
//
// Does not register the track events. Use InitPerfettoWithTrackEvents to register them.
void InitPerfettoSystemBackend();

// Initializes Perfetto tracing in system-wide mode and registers the track event data provider.
// The template parameter is the type of track event.
// - If you used PERFETTO_DEFINE_CATEGORIES():
//      InitPerfettoWithTrackEvents<perfetto::TrackEvent>()
// - If you used PERFETTO_DEFINE_CATEGORIES_IN_NAMESPACE(your_ns):
//      InitPerfettoWithTrackEvents<your_ns::TrackEvent>()
template <class TrackEventT>
void InitPerfettoWithTrackEvents() {
    InitPerfettoSystemBackend();
    TrackEventT::Register();
}

}  // namespace android::sdv
