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

//! Publisher for measuring throughput of Pub/Sub

use sdvgenerated::benchmark_publisher::BenchmarkPublisher;

use benchmark_messages_catalog::benchmark::*;
use sdvgenerated::topics::publisher::sdv_benchmark::*;

use std::{
    thread,
    time::{Duration, Instant},
};

const PER_DATA_SIZE_DURATION: Duration = Duration::from_secs(10);

fn main() {
    let mut service = BenchmarkPublisher::new();

    macro_rules! message_size_case {
        ($info:ty, $topic:ty, $size:literal, $fn_name:ident) => {{
            // As this is time based, the ready message signals when you or the supervisor can start the subscriber
            println!("ready {}", $size);

            let mut message = <$info>::new();
            let data: Vec<u8> = vec![1; $size];

            let start_time = Instant::now();

            loop {
                // delay between publishing because publishing too quickly produced errors
                thread::sleep(Duration::from_micros(1000));

                let topic = <$topic>::ONE;
                message.data.clone_from(&data);

                if let Err(err) = service.$fn_name(&topic, &message) {
                    println!("Error publishing {:?}", err)
                }

                if start_time.elapsed() >= PER_DATA_SIZE_DURATION {
                    break;
                }
            }
        }}
    }

    if let Err(err) = service.start() {
        println!("Service starting failed: {:?}", err);
        return;
    }

    println!("Publisher started.");

    message_size_case!(
        BenchmarkInfo128B,
        BenchmarkInfo128BTopics,
        128,
        sdv_benchmark_benchmark_info128_b_publish
    );
    message_size_case!(
        BenchmarkInfo256B,
        BenchmarkInfo256BTopics,
        256,
        sdv_benchmark_benchmark_info256_b_publish
    );
    message_size_case!(
        BenchmarkInfo512B,
        BenchmarkInfo512BTopics,
        512,
        sdv_benchmark_benchmark_info512_b_publish
    );
    message_size_case!(
        BenchmarkInfo1KB,
        BenchmarkInfo1KBTopics,
        1024,
        sdv_benchmark_benchmark_info1_kb_publish
    );
    message_size_case!(
        BenchmarkInfo2KB,
        BenchmarkInfo2KBTopics,
        2048,
        sdv_benchmark_benchmark_info2_kb_publish
    );
    message_size_case!(
        BenchmarkInfo4KB,
        BenchmarkInfo4KBTopics,
        4096,
        sdv_benchmark_benchmark_info4_kb_publish
    );
    message_size_case!(
        BenchmarkInfo8KB,
        BenchmarkInfo8KBTopics,
        8192,
        sdv_benchmark_benchmark_info8_kb_publish
    );
    message_size_case!(
        BenchmarkInfo16KB,
        BenchmarkInfo16KBTopics,
        16384,
        sdv_benchmark_benchmark_info16_kb_publish
    );
    message_size_case!(
        BenchmarkInfo32KB,
        BenchmarkInfo32KBTopics,
        32768,
        sdv_benchmark_benchmark_info32_kb_publish
    );
    message_size_case!(
        BenchmarkInfo64KB,
        BenchmarkInfo64KBTopics,
        65536,
        sdv_benchmark_benchmark_info64_kb_publish
    );
    message_size_case!(
        BenchmarkInfo128KB,
        BenchmarkInfo128KBTopics,
        131072,
        sdv_benchmark_benchmark_info128_kb_publish
    );
    message_size_case!(
        BenchmarkInfo256KB,
        BenchmarkInfo256KBTopics,
        262144,
        sdv_benchmark_benchmark_info256_kb_publish
    );
    message_size_case!(
        BenchmarkInfo512KB,
        BenchmarkInfo512KBTopics,
        524288,
        sdv_benchmark_benchmark_info512_kb_publish
    );
    message_size_case!(
        BenchmarkInfo1MB,
        BenchmarkInfo1MBTopics,
        1048576,
        sdv_benchmark_benchmark_info1_mb_publish
    );
}
