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

//! Subscriber for measuring throughput of Pub/Sub

use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use clap::Parser;

use sdv_middleware_pubsub::EnumTopic;
use sdv_middleware_pubsub::Result;
use sdvgenerated::benchmark_subscriber::BenchmarkSubscriber;
use sdvgenerated::benchmark_subscriber::BenchmarkSubscriberCallbacks;

use benchmark_messages_catalog::benchmark::*;
use sdvgenerated::topics::subscriber::sdv_benchmark::*;

#[derive(Parser, Clone)]
struct CliArgs {
    message_size: u32,
}

const WARMUP_DURATION: Duration = Duration::from_secs(2);
const BENCHMARK_DURATION: Duration = Duration::from_secs(5);

macro_rules! callback_for {
    ($topic:ty, $info:ty, $mutex:expr) => {{
        let mutex = $mutex;
        Box::new(move |topic: &$topic, data: Result<$info>| {
            if let Ok(msg) = data {
                *mutex.lock().unwrap() += msg.data.len();
            } else {
                eprintln!("Error reading data on {}!", topic.get_name());
            }
        })
    }};
}

fn main() {
    let args = CliArgs::parse();

    let received = Arc::new(Mutex::new(0));

    let mut service = BenchmarkSubscriber::new(BenchmarkSubscriberCallbacks {
        sdv_benchmark_benchmark_info128_b_cb: callback_for!(
            BenchmarkInfo128BTopics,
            BenchmarkInfo128B,
            received.clone()
        ),
        sdv_benchmark_benchmark_info256_b_cb: callback_for!(
            BenchmarkInfo256BTopics,
            BenchmarkInfo256B,
            received.clone()
        ),
        sdv_benchmark_benchmark_info512_b_cb: callback_for!(
            BenchmarkInfo512BTopics,
            BenchmarkInfo512B,
            received.clone()
        ),
        sdv_benchmark_benchmark_info1_kb_cb: callback_for!(
            BenchmarkInfo1KBTopics,
            BenchmarkInfo1KB,
            received.clone()
        ),
        sdv_benchmark_benchmark_info2_kb_cb: callback_for!(
            BenchmarkInfo2KBTopics,
            BenchmarkInfo2KB,
            received.clone()
        ),
        sdv_benchmark_benchmark_info4_kb_cb: callback_for!(
            BenchmarkInfo4KBTopics,
            BenchmarkInfo4KB,
            received.clone()
        ),
        sdv_benchmark_benchmark_info8_kb_cb: callback_for!(
            BenchmarkInfo8KBTopics,
            BenchmarkInfo8KB,
            received.clone()
        ),
        sdv_benchmark_benchmark_info16_kb_cb: callback_for!(
            BenchmarkInfo16KBTopics,
            BenchmarkInfo16KB,
            received.clone()
        ),
        sdv_benchmark_benchmark_info32_kb_cb: callback_for!(
            BenchmarkInfo32KBTopics,
            BenchmarkInfo32KB,
            received.clone()
        ),
        sdv_benchmark_benchmark_info64_kb_cb: callback_for!(
            BenchmarkInfo64KBTopics,
            BenchmarkInfo64KB,
            received.clone()
        ),
        sdv_benchmark_benchmark_info128_kb_cb: callback_for!(
            BenchmarkInfo128KBTopics,
            BenchmarkInfo128KB,
            received.clone()
        ),
        sdv_benchmark_benchmark_info256_kb_cb: callback_for!(
            BenchmarkInfo256KBTopics,
            BenchmarkInfo256KB,
            received.clone()
        ),
        sdv_benchmark_benchmark_info512_kb_cb: callback_for!(
            BenchmarkInfo512KBTopics,
            BenchmarkInfo512KB,
            received.clone()
        ),
        sdv_benchmark_benchmark_info1_mb_cb: callback_for!(
            BenchmarkInfo1MBTopics,
            BenchmarkInfo1MB,
            received.clone()
        ),
    });

    if let Err(err) = service.start() {
        eprintln!("Failed to start service: {:?}", err);
        return;
    }

    // Warmup because there are always some errors at startup
    thread::sleep(WARMUP_DURATION);

    let start = Instant::now();
    let received_before = *received.lock().unwrap();

    thread::sleep(BENCHMARK_DURATION);

    let received_after = *received.lock().unwrap();

    let transferred_bytes = (received_after - received_before) as f64;

    let one_megabyte = (1 << 20) as f64;
    let transferred_mb = transferred_bytes / one_megabyte;
    let throughput = transferred_mb / start.elapsed().as_secs_f64();

    println!("{},{},", args.message_size, throughput);

    std::process::exit(0);
}
