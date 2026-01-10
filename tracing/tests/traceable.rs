// Copyright (C) 2026 The Android Open Source Project
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//     http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.

//! A minimal sample that emits Perfetto events in a loop for a few seconds.

use std::time::{Duration, Instant};
use tracing::info_span;

#[tracing::instrument]
fn tracing_instrument_macro_test() {
    std::thread::sleep(Duration::from_millis(50));
}

fn main() {
    sdv_tracing::init_tracing();

    let run_duration = Duration::from_secs(2);
    println!("Running for {} sec", run_duration.as_secs());

    tracing_instrument_macro_test();

    let now = Instant::now();
    while now.elapsed() < run_duration {
        let _span = info_span!("SDV tracing integration test: Rust traceable").entered();
        std::thread::sleep(Duration::from_millis(50));
    }
}
