// Copyright 2024 Google LLC
//! Server for measuring throughput and latency of RPC

use std::sync::Arc;

use benchmark_messages_catalog::benchmark_rpc::{BenchmarkRequest, BenchmarkResponse};
use sdvgenerated::benchmark_supplier::BenchmarkSupplier;
use sdvgenerated::sdv_benchmark_benchmark_service_interface::BenchmarkService;
use sdvmiddleware_rpc::{error::RpcError, RpcResult};

// 10 bytes less than 4 megabytes
// 4 MB is the default max message size for gRPC
// when trying to send 4 MB though, I get an RPC Error saying
// "Received message larger than max (4194314 vs. 4194304)"
// so there seems to be some extra bytes added to the data
const MAX_SIZE: usize = 4194294;

#[derive(Debug)]
struct BenchmarkServiceImpl {
    buffer: Vec<u8>,
}

impl BenchmarkServiceImpl {
    fn new() -> Self {
        Self { buffer: vec![1; MAX_SIZE] }
    }
}

impl BenchmarkService for BenchmarkServiceImpl {
    fn get_benchmark_data(&self, request: BenchmarkRequest) -> RpcResult<BenchmarkResponse> {
        let mut response = BenchmarkResponse::new();

        if request.size as usize > MAX_SIZE {
            return Err(RpcError::InvalidRequest);
        }

        response.data = vec![0; request.size as usize];
        response.data.copy_from_slice(&self.buffer[..request.size as usize]);

        Ok(response)
    }
}

fn main() {
    let service = BenchmarkSupplier::new();
    let interface = Arc::new(BenchmarkServiceImpl::new());
    service.sdv_benchmark_benchmark_service_server.register_service_interface(interface);

    println!("RPC server started");

    loop {
        std::thread::park();
    }
}
