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
        sdv_benchmark_benchmark_info128_b_cb: callback_for!(
            BenchmarkInfo128BTopics,
            BenchmarkInfo128B,
            ctx.clone(),
            tx.clone(),
            128
        ),
        sdv_benchmark_benchmark_info256_b_cb: callback_for!(
            BenchmarkInfo256BTopics,
            BenchmarkInfo256B,
            ctx.clone(),
            tx.clone(),
            256
        ),
        sdv_benchmark_benchmark_info512_b_cb: callback_for!(
            BenchmarkInfo512BTopics,
            BenchmarkInfo512B,
            ctx.clone(),
            tx.clone(),
            512
        ),
        sdv_benchmark_benchmark_info1_kb_cb: callback_for!(
            BenchmarkInfo1KBTopics,
            BenchmarkInfo1KB,
            ctx.clone(),
            tx.clone(),
            1024
        ),
        sdv_benchmark_benchmark_info2_kb_cb: callback_for!(
            BenchmarkInfo2KBTopics,
            BenchmarkInfo2KB,
            ctx.clone(),
            tx.clone(),
            2048
        ),
        sdv_benchmark_benchmark_info4_kb_cb: callback_for!(
            BenchmarkInfo4KBTopics,
            BenchmarkInfo4KB,
            ctx.clone(),
            tx.clone(),
            4096
        ),
        sdv_benchmark_benchmark_info8_kb_cb: callback_for!(
            BenchmarkInfo8KBTopics,
            BenchmarkInfo8KB,
            ctx.clone(),
            tx.clone(),
            8192
        ),
        sdv_benchmark_benchmark_info16_kb_cb: callback_for!(
            BenchmarkInfo16KBTopics,
            BenchmarkInfo16KB,
            ctx.clone(),
            tx.clone(),
            16384
        ),
        sdv_benchmark_benchmark_info32_kb_cb: callback_for!(
            BenchmarkInfo32KBTopics,
            BenchmarkInfo32KB,
            ctx.clone(),
            tx.clone(),
            32768
        ),
        sdv_benchmark_benchmark_info64_kb_cb: callback_for!(
            BenchmarkInfo64KBTopics,
            BenchmarkInfo64KB,
            ctx.clone(),
            tx.clone(),
            65536
        ),
        sdv_benchmark_benchmark_info128_kb_cb: callback_for!(
            BenchmarkInfo128KBTopics,
            BenchmarkInfo128KB,
            ctx.clone(),
            tx.clone(),
            131072
        ),
        sdv_benchmark_benchmark_info256_kb_cb: callback_for!(
            BenchmarkInfo256KBTopics,
            BenchmarkInfo256KB,
            ctx.clone(),
            tx.clone(),
            262144
        ),
        sdv_benchmark_benchmark_info512_kb_cb: callback_for!(
            BenchmarkInfo512KBTopics,
            BenchmarkInfo512KB,
            ctx.clone(),
            tx.clone(),
            524288
        ),
        sdv_benchmark_benchmark_info1_mb_cb: callback_for!(
            BenchmarkInfo1MBTopics,
            BenchmarkInfo1MB,
            ctx.clone(),
            tx.clone(),
            1048576
        ),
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

    message_size_case!(
        BenchmarkInfo128B,
        BenchmarkInfo128BTopics,
        128,
        sdv_benchmark_benchmark_info128_b_publish,
        ctx.clone()
    );
    message_size_case!(
        BenchmarkInfo256B,
        BenchmarkInfo256BTopics,
        256,
        sdv_benchmark_benchmark_info256_b_publish,
        ctx.clone()
    );
    message_size_case!(
        BenchmarkInfo512B,
        BenchmarkInfo512BTopics,
        512,
        sdv_benchmark_benchmark_info512_b_publish,
        ctx.clone()
    );
    message_size_case!(
        BenchmarkInfo1KB,
        BenchmarkInfo1KBTopics,
        1024,
        sdv_benchmark_benchmark_info1_kb_publish,
        ctx.clone()
    );
    message_size_case!(
        BenchmarkInfo2KB,
        BenchmarkInfo2KBTopics,
        2048,
        sdv_benchmark_benchmark_info2_kb_publish,
        ctx.clone()
    );
    message_size_case!(
        BenchmarkInfo4KB,
        BenchmarkInfo4KBTopics,
        4096,
        sdv_benchmark_benchmark_info4_kb_publish,
        ctx.clone()
    );
    message_size_case!(
        BenchmarkInfo8KB,
        BenchmarkInfo8KBTopics,
        8192,
        sdv_benchmark_benchmark_info8_kb_publish,
        ctx.clone()
    );
    message_size_case!(
        BenchmarkInfo16KB,
        BenchmarkInfo16KBTopics,
        16384,
        sdv_benchmark_benchmark_info16_kb_publish,
        ctx.clone()
    );
    message_size_case!(
        BenchmarkInfo32KB,
        BenchmarkInfo32KBTopics,
        32768,
        sdv_benchmark_benchmark_info32_kb_publish,
        ctx.clone()
    );
    message_size_case!(
        BenchmarkInfo64KB,
        BenchmarkInfo64KBTopics,
        65536,
        sdv_benchmark_benchmark_info64_kb_publish,
        ctx.clone()
    );
    message_size_case!(
        BenchmarkInfo128KB,
        BenchmarkInfo128KBTopics,
        131072,
        sdv_benchmark_benchmark_info128_kb_publish,
        ctx.clone()
    );
    message_size_case!(
        BenchmarkInfo256KB,
        BenchmarkInfo256KBTopics,
        262144,
        sdv_benchmark_benchmark_info256_kb_publish,
        ctx.clone()
    );
    message_size_case!(
        BenchmarkInfo512KB,
        BenchmarkInfo512KBTopics,
        524288,
        sdv_benchmark_benchmark_info512_kb_publish,
        ctx.clone()
    );
    message_size_case!(
        BenchmarkInfo1MB,
        BenchmarkInfo1MBTopics,
        1048576,
        sdv_benchmark_benchmark_info1_mb_publish,
        ctx.clone()
    );
}
