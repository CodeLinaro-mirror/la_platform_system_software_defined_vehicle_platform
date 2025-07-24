// Copyright 2025 Google LLC

#include "sdv/tracing_init.h"

#include "gtest/gtest.h"
#include "perfetto/tracing/tracing.h"

// A fake track event type for testing.
struct FakeTrackEvent {
    static inline bool is_registered = false;

    static void Register() { is_registered = true; }

    static void Reset() { is_registered = false; }

    static bool IsRegistered() { return is_registered; }
};

TEST(InitPerfettoSystemBackend, InitSucceeds) {
    perfetto::Tracing::ResetForTesting();
    ASSERT_FALSE(perfetto::Tracing::IsInitialized());

    android::sdv::InitPerfettoSystemBackend();

    ASSERT_TRUE(perfetto::Tracing::IsInitialized());
}

TEST(InitPerfettoWithTrackEvents, EventRegistered) {
    perfetto::Tracing::ResetForTesting();
    FakeTrackEvent::Reset();
    ASSERT_FALSE(perfetto::Tracing::IsInitialized());
    ASSERT_FALSE(FakeTrackEvent::IsRegistered());

    android::sdv::InitPerfettoWithTrackEvents<FakeTrackEvent>();

    ASSERT_TRUE(perfetto::Tracing::IsInitialized());
    ASSERT_TRUE(FakeTrackEvent::IsRegistered());
}
