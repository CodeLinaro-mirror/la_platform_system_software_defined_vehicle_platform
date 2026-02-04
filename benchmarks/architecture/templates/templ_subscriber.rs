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
//<CALLBACKS>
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
