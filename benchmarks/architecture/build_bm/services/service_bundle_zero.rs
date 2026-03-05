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

//! Shared library implementing 'Publisher0' service bundle logic.

use benchmark_messages_big_catalog::pubsub::BenchmarkInfo128B0;
use log::debug;
use sdv::mw::SdvComms;
use sdv_mw_rs_com_android_sdv_sample_benchmark_publisher0::Publisher0;
use std::sync::Arc;
use tokio_util::sync::CancellationToken;

sdv::lifecycle::register_service_bundle!(Publisher0ServiceBundle);

struct Publisher0ServiceBundle {
    // Used to shutdown a runtime after on_stop request
    cancellation_token: Option<CancellationToken>,
    // Entry point for comm stack APIs
    context: sdv::comms::ContextRef,
}

impl ServiceBundle for Publisher0ServiceBundle {
    // Called once with the process creation
    fn new(context: sdv::comms::ContextRef) -> Publisher0ServiceBundle {
        Publisher0ServiceBundle { cancellation_token: None, context }
    }

    // Called on request to start a service bundle
    fn on_start(&mut self) {
        let context = self.context;
        // Create a cancellation token and pass it down the thread to a runtime
        let cancellation_token = CancellationToken::new();
        self.cancellation_token = Some(cancellation_token.clone());
        let Ok(runtime) = tokio::runtime::Builder::new_current_thread().enable_time().build()
        else {
            panic!("Failed to start the runtime!");
        };
        // Since we must not block the current thread - we spawn our own and detach it
        let _ = std::thread::spawn(move || {
            // Due to async nature of MW/Comms APIs we have to execute a service bundle inside
            // a runtime (Tokio)
            runtime.block_on(async move {
                // Create a middleware generated service bundle object
                let service_bundle =
                    match Publisher0::new(Arc::new(SdvComms{context})).await {
                        Ok(service) => service,
                        Err(e) => panic!("{e}"),
                    };
                // Call `sdv_main` which contains a business logic. The function is not supposed to
                // return. The execution must be halted only by on_stop request coming from the
                // lifecycle manager.
                // At this point the service bundle units can be already discovered through SD.
                let res = tokio::select! {
                    res = sdv_main(service_bundle) => res,
                    () = cancellation_token.cancelled() => Err(sdv::status::SdvStatus::new(sdv::status::SdvStatusCode::Cancelled)),
                };
                debug!("Service bundle loop stopped: {res:?}.");
            });
            // Manually drop the runtime for transparency reason. It will immediately stop all the
            // execution of a business logic and gracefully free all the allocated resources.
            // Discovering of service units offered by this service bundle are no longer possible.
            // NOTE: It will NOT stop any thread created by users themselves. For example by
            // calling `tokio::spawn_blocking` or `std::thread::spawn`. Developers should handle
            // such cases on their own.
            drop(runtime);
        });
    }

    // Called on request to stop a service bundle
    fn on_stop(&mut self) {
        // Trigger cancellation token to exit Tokio runtime execution and drop it
        self.cancellation_token.as_mut().expect("Must have been created on_start").cancel();
        self.cancellation_token = None;
    }
}

// 'sdv_main' is supposed to serve as an entry point for all the business logic of a service.
// The code above might be replace by a single macro which should be used to annotated this
// function.
async fn sdv_main(mut service_bundle: Publisher0) -> sdv::status::SdvResult<()> {
    // Take ownership of two publications from service bundle and put them in an array.
    let tp_publishers: Vec<sdv::mw::Publisher<BenchmarkInfo128B0>> =
        sdv_mw_rs_com_android_sdv_sample_benchmark_publisher0::publisher::Variant::<
            BenchmarkInfo128B0,
        >::ALL_VARIANTS
            .iter()
            .map(|v| service_bundle.take_publisher(*v).expect("Must not be taken"))
            .collect();

    let mut interval = tokio::time::interval(tokio::time::Duration::from_millis(1000));
    loop {
        interval.tick().await;
        // Go though publications and publish a message each second
        for publisher in &tp_publishers {
            let message = BenchmarkInfo128B0 { data: vec![1; 128], ..Default::default() };
            publisher.publish(&message)?;
        }
    }
}
