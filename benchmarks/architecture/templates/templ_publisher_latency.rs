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

//! Publisher for measuring latency of Pub/Sub

use sdv_middleware_pubsub::{EnumTopic, Result};
use sdvgenerated::benchmark_publisher_latency::{
    BenchmarkPublisherLatency, BenchmarkPublisherLatencyCallbacks,
};

use benchmark_messages_catalog::benchmark::*;
use sdvgenerated::topics::publisher::sdv_benchmark::*;

use std::sync::mpsc;
use std::sync::{Arc, Mutex};
use std::{
    thread,
    time::{Duration, Instant},
};

use clap::Parser;

#[derive(Parser, Clone)]
struct CliArgs {
    #[arg(short, long, default_value = "100")]
    iterations: u32,
}

struct BenchmarkContext {
    is_warmup: bool,
    start: Instant,
}

macro_rules! callback_for {
    ($topic:ident, $info:ty, $ctx:expr, $tx:expr, $size:literal) => {{
        let ctx = $ctx;
        let tx = $tx;

        Box::new(
            move |topic: &sdvgenerated::topics::subscriber::sdv_benchmark::$topic,
                  data: Result<$info>| {
                if let Ok(_msg) = data {
                    let locked_ctx = ctx.lock().unwrap();
                    if !locked_ctx.is_warmup {
                        println!("{},{},", $size, locked_ctx.start.elapsed().as_micros());

                        tx.send(1).unwrap();
                    }
                } else {
                    eprintln!("Error reading data on {}!", topic.get_name());
                }
            },
        )
    }};
}

fn main() {
    let args = CliArgs::parse();

    let ctx = Arc::new(Mutex::new(BenchmarkContext { is_warmup: true, start: Instant::now() }));

    let (tx, rx) = mpsc::channel::<i32>();

    let mut service = BenchmarkPublisherLatency::new(BenchmarkPublisherLatencyCallbacks {
//<CALLBACKS>
    });

    macro_rules! message_size_case {
        ($info:ty, $topic:ident, $size:literal, $fn_name:ident, $ctx:expr) => {{
            let ctx = $ctx;

            // Warmup because there are always some errors at startup
            thread::sleep(Duration::from_secs(2));

            ctx.lock().unwrap().is_warmup = false;

            let mut message = <$info>::new();
            message.data.resize($size, 1);

            for _ in 0..args.iterations {
                ctx.lock().unwrap().start = Instant::now();

                if let Err(err) = service.$fn_name(&$topic::ONE, &message) {
                    eprintln!("Error publishing {:?}", err)
                }

                let _ = rx.recv();
            }
        }};
    }

    if let Err(err) = service.start() {
        eprintln!("Service starting failed: {:?}", err);
        return;
    }

    //<RUN_BLOCK>
}
