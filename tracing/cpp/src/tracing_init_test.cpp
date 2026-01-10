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
