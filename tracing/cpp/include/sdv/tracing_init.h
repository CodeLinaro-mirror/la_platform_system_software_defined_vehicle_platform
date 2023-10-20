/*
 * Copyright 2023 Google LLC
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
