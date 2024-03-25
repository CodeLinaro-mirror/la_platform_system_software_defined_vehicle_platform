// Copyright 2023 Google LLC

//! A minimal sample that emits Perfetto events in a loop for a few seconds.

use std::time::{Duration, Instant};
use tracing::info_span;

fn main() {
    sdv_tracing::init_tracing();

    // TODO: b/330492537 - Decrease the duration to 2 seconds again.
    let run_duration = Duration::from_secs(5);
    println!("Running for {} sec", run_duration.as_secs());

    let now = Instant::now();
    while now.elapsed() < run_duration {
        let _span = info_span!("SDV tracing integration test: Rust traceable").entered();
        std::thread::sleep(Duration::from_millis(50));
    }
}
