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

//! Subscriber for measuring latency of Pub/Sub

use sdv_middleware_pubsub::{EnumTopic, Result};
use sdvgenerated::benchmark_subscriber_latency::{
    BenchmarkSubscriberLatency, BenchmarkSubscriberLatencyCallbacks,
};
use sdvgenerated::topics;

use benchmark_messages_catalog::benchmark::*;

use std::sync::{Arc, Mutex, OnceLock};
use std::thread;

macro_rules! callback_for {
    ($topic:ident, $info:ty, $service:expr, $fn_name:ident) => {{
        let service = $service;
        Box::new(move |topic: &topics::subscriber::sdv_benchmark::$topic, data: Result<$info>| {
            if let Ok(msg) = data {
                let mut locked_service = service.lock().unwrap();
                if let Err(err) = locked_service
                    .get_mut()
                    .unwrap()
                    .$fn_name(&topics::publisher::sdv_benchmark::$topic::TWO, &msg)
                {
                    eprintln!("Error publishing {:?}", err)
                }
            } else {
                eprintln!("Error reading data on {}!", topic.get_name());
            }
        })
    }};
}

fn main() {
    let service = Arc::new(Mutex::new(OnceLock::<BenchmarkSubscriberLatency>::new()));

    service.lock().unwrap().get_or_init(|| {
        BenchmarkSubscriberLatency::new(BenchmarkSubscriberLatencyCallbacks {
            sdv_benchmark_benchmark_info128_b_cb: callback_for!(
                BenchmarkInfo128BTopics,
                BenchmarkInfo128B,
                service.clone(),
                sdv_benchmark_benchmark_info128_b_publish
            ),
            sdv_benchmark_benchmark_info256_b_cb: callback_for!(
                BenchmarkInfo256BTopics,
                BenchmarkInfo256B,
                service.clone(),
                sdv_benchmark_benchmark_info256_b_publish
            ),
            sdv_benchmark_benchmark_info512_b_cb: callback_for!(
                BenchmarkInfo512BTopics,
                BenchmarkInfo512B,
                service.clone(),
                sdv_benchmark_benchmark_info512_b_publish
            ),
            sdv_benchmark_benchmark_info1_kb_cb: callback_for!(
                BenchmarkInfo1KBTopics,
                BenchmarkInfo1KB,
                service.clone(),
                sdv_benchmark_benchmark_info1_kb_publish
            ),
            sdv_benchmark_benchmark_info2_kb_cb: callback_for!(
                BenchmarkInfo2KBTopics,
                BenchmarkInfo2KB,
                service.clone(),
                sdv_benchmark_benchmark_info2_kb_publish
            ),
            sdv_benchmark_benchmark_info4_kb_cb: callback_for!(
                BenchmarkInfo4KBTopics,
                BenchmarkInfo4KB,
                service.clone(),
                sdv_benchmark_benchmark_info4_kb_publish
            ),
            sdv_benchmark_benchmark_info8_kb_cb: callback_for!(
                BenchmarkInfo8KBTopics,
                BenchmarkInfo8KB,
                service.clone(),
                sdv_benchmark_benchmark_info8_kb_publish
            ),
            sdv_benchmark_benchmark_info16_kb_cb: callback_for!(
                BenchmarkInfo16KBTopics,
                BenchmarkInfo16KB,
                service.clone(),
                sdv_benchmark_benchmark_info16_kb_publish
            ),
            sdv_benchmark_benchmark_info32_kb_cb: callback_for!(
                BenchmarkInfo32KBTopics,
                BenchmarkInfo32KB,
                service.clone(),
                sdv_benchmark_benchmark_info32_kb_publish
            ),
            sdv_benchmark_benchmark_info64_kb_cb: callback_for!(
                BenchmarkInfo64KBTopics,
                BenchmarkInfo64KB,
                service.clone(),
                sdv_benchmark_benchmark_info64_kb_publish
            ),
            sdv_benchmark_benchmark_info128_kb_cb: callback_for!(
                BenchmarkInfo128KBTopics,
                BenchmarkInfo128KB,
                service.clone(),
                sdv_benchmark_benchmark_info128_kb_publish
            ),
            sdv_benchmark_benchmark_info256_kb_cb: callback_for!(
                BenchmarkInfo256KBTopics,
                BenchmarkInfo256KB,
                service.clone(),
                sdv_benchmark_benchmark_info256_kb_publish
            ),
            sdv_benchmark_benchmark_info512_kb_cb: callback_for!(
                BenchmarkInfo512KBTopics,
                BenchmarkInfo512KB,
                service.clone(),
                sdv_benchmark_benchmark_info512_kb_publish
            ),
            sdv_benchmark_benchmark_info1_mb_cb: callback_for!(
                BenchmarkInfo1MBTopics,
                BenchmarkInfo1MB,
                service.clone(),
                sdv_benchmark_benchmark_info1_mb_publish
            ),
        })
    });

    if let Err(err) = service.lock().unwrap().get_mut().unwrap().start() {
        println!("Service starting failed: {:?}", err);
    }

    loop {
        thread::park();
    }
}
