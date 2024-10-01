// Copyright 2024 Google LLC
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
//<CALLBACKS>
    })
    });

    if let Err(err) = service.lock().unwrap().get_mut().unwrap().start() {
        println!("Service starting failed: {:?}", err);
    }

    loop {
        thread::park();
    }
}
