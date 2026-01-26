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

//! Client for measuring throughput and latency of RPC

use benchmark_messages_catalog::benchmark_rpc::BenchmarkRequest;
use sdvgenerated::benchmark_consumer::BenchmarkConsumer;
use sdvgenerated::sdv_benchmark_benchmark_service_interface::BenchmarkService;
use sdvgenerated_rpc_sdv_benchmark_benchmark_service::client::BenchmarkServiceClient;

use clap::Parser;
use std::ops::Range;
use std::sync::Arc;
use std::time::{Duration, Instant};

#[derive(Parser)]
struct CliArgs {
    #[arg(short, long)]
    latency: bool,

    #[arg(short, long, default_value = "100")]
    iterations: u32,
}

// data range, 2^7=128 bytes to 2^20=1mb
const DATA_EXP_RANGE: Range<u32> = 7..21;

const THROUGHPUT_DURATION: Duration = Duration::from_secs(5);

fn run_latency_benchmark(client: Arc<BenchmarkServiceClient>, iterations: u32) {
    eprintln!("Data-Size,MB/s,");
    for exp in DATA_EXP_RANGE {
        let size = 2_u64.pow(exp);
        let req = BenchmarkRequest { size, ..Default::default() };

        for _ in 0..iterations {
            let start = Instant::now();

            let _ = client.get_benchmark_data(req.clone());

            println!("{},{},", size, start.elapsed().as_micros());
        }
    }
}

fn run_throughput_benchmark(client: Arc<BenchmarkServiceClient>) {
    eprintln!("Data-Size,MB/s,");
    for exp in DATA_EXP_RANGE {
        let size = 2_u64.pow(exp);
        let req = BenchmarkRequest { size, ..Default::default() };

        let mut received: u64 = 0;
        let start = Instant::now();

        while start.elapsed() < THROUGHPUT_DURATION {
            if let Ok(res) = client.get_benchmark_data(req.clone()) {
                received += res.data.len() as u64;
            }
        }

        let duration = start.elapsed().as_secs_f64();
        let received_mb = received as f64 / (1 << 20) as f64;
        let throughput = received_mb / duration;

        println!("{},{},", size, throughput);
    }
}

fn main() {
    let args = CliArgs::parse();

    let service = BenchmarkConsumer::new();
    let client = service.get_sdv_benchmark_benchmark_service_client("BenchmarkSupplier");

    if args.latency {
        run_latency_benchmark(client, args.iterations);
    } else {
        run_throughput_benchmark(client);
    }
}
