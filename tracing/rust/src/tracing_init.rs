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

//! Resuable default tracing initialization.

use atrace_tracing_subscriber::AtraceSubscriber;
use sdv_status_rs::{SdvResult, SdvStatus, SdvStatusCode};
use tracing_subscriber::prelude::__tracing_subscriber_SubscriberExt;
use tracing_subscriber::util::SubscriberInitExt;

fn init_error_as_sdv_status(err: tracing_subscriber::util::TryInitError) -> SdvStatus {
    // In practice, a TryInitError should only happen if a subscriber already exists.
    // However, there is no structured way to determine that, so we set Unknown status code and rely on a human-readable message.
    SdvStatus::with_message(SdvStatusCode::Unknown, format!("{err}"))
}

/// Initializes tracing with ATrace subscriber. Fails if a subscriber has already been initialized.
pub fn try_init_tracing() -> SdvResult<()> {
    tracing_subscriber::registry()
        .with(AtraceSubscriber::default().with_filter())
        .try_init()
        .map_err(init_error_as_sdv_status)?;
    Ok(())
}

/// Initializes tracing with ATrace subscriber. Panic if it fails.
pub fn init_tracing() {
    try_init_tracing().expect("Failed to initialize tracing");
}

#[cfg(test)]
mod tests {
    use super::*;
    use tracing::dispatcher;

    #[test]
    fn initialization_succeeds() {
        assert!(!dispatcher::has_been_set());

        let result = try_init_tracing();

        assert!(result.is_ok());
        assert!(dispatcher::has_been_set());
    }

    #[test]
    fn initialization_fails_no_panic_when_called_twice() {
        init_tracing();

        let result = try_init_tracing();
        assert!(result.is_err());
        assert!(result
            .err()
            .unwrap()
            .to_string()
            .contains("a global default trace dispatcher has already been set"));
    }

    #[test]
    #[should_panic]
    fn initialization_fails_panic_when_called_twice() {
        init_tracing();

        init_tracing();
    }
}
