// Copyright 2023 Google LLC

//! Resuable default tracing initialization.

use atrace_tracing_subscriber::AtraceSubscriber;
use tracing_subscriber::prelude::__tracing_subscriber_SubscriberExt;
use tracing_subscriber::util::SubscriberInitExt;

/// Initializes tracing with ATrace subscriber.
pub fn try_init_tracing() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::registry().with(AtraceSubscriber::default().with_filter()).try_init()?;
    Ok(())
}

/// Initializes tracing with ATrace subscriber. Panic if it fails.
pub fn init_tracing() {
    try_init_tracing().expect("Failed to initialize tracing");
}
