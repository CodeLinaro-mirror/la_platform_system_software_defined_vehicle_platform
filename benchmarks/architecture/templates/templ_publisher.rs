// Copyright 2024 Google LLC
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

    //<RUN_BLOCK>
}
