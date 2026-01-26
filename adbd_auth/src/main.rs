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

//! adbd_auth service
// This service implements an oversimplified version of adbd key authentication, and is only
// a sample how such a service could be implemented, and does not fulfil security requirements
// for a production system, and is only intended to enable testing on user builds.
// Any production version must implement a proper verify_key function that ensures that only
// trusted connections are accepted, and old keys are invalidated.
// TODO(b/430823209): Implement key verification mechanism.

use anyhow::{Context, Result};
use nix::sys::socket::{
    connect, recv, send, socket, AddressFamily, MsgFlags, SockFlag, SockType, UnixAddr,
};
use nix::unistd::close;
use std::os::fd::OwnedFd;
use std::os::unix::io::AsRawFd;
use std::path::Path;

// The socket that adbd will connect to.
const ADBD_AUTH_SOCKET_PATH: &str = "/dev/socket/adbd";

fn main() -> Result<()> {
    // Initialize the Android logger.
    sdv_log::init_logger("adbd_auth_service")?;
    log::info!("Starting...");

    process_requests()
}

// open the socket connection and receive new messages
fn process_requests() -> Result<()> {
    // 1. Create a client socket.
    let sock = socket(AddressFamily::Unix, SockType::SeqPacket, SockFlag::empty(), None)
        .context("Failed to create client seqpacket socket")?;

    // 2. Connect to the adbd server socket.
    let addr = UnixAddr::new(Path::new(ADBD_AUTH_SOCKET_PATH))
        .context("Failed to create UnixAddr for adbd socket")?;
    connect(sock.as_raw_fd(), &addr).context("Failed to connect to adbd socket")?;
    log::info!("Successfully connected to adbd socket. Waiting for auth packets.");

    let mut buf = [0u8; 4096]; // Buffer for receiving packets.

    // 3. Loop, receiving and sending packets.
    loop {
        // recv() is a blocking call that reads a single, complete packet.
        let bytes_read = match recv(sock.as_raw_fd(), &mut buf, MsgFlags::empty()) {
            Ok(0) => {
                // 0 bytes read means the server (adbd) has closed the connection.
                close(sock.as_raw_fd()).context("Failed to close client socket")?;
                return Ok(());
            }
            Ok(n) => n,
            Err(e) => {
                close(sock.as_raw_fd()).context("Failed to close client socket")?;
                return Err(e).context("Error receiving packet from adbd");
            }
        };

        process_message(&sock, buf, bytes_read)?;
    }
}

// Process a single message.
fn process_message(sock: &OwnedFd, buf: [u8; 4096], bytes_read: usize) -> Result<()> {
    let packet = &buf[..bytes_read];
    // The packet format is "CMD<payload>" (e.g., "PK<key_string>").
    if packet.len() < 2 {
        log::warn!("Received malformed packet (too short).");
        return Ok(());
    }

    let cmd = &packet[0..2];
    let payload = String::from_utf8_lossy(&packet[2..]);

    log::info!("Received command: '{}'", std::str::from_utf8(cmd).unwrap_or("??"));

    match cmd {
        // "PK" for PublicKey verification request.
        b"PK" => {
            log::info!(
                "Received public key for verification: {}...",
                payload.chars().take(40).collect::<String>()
            );
            let response = if verify_key(payload.to_string()) { b"OK" } else { b"NO" };
            send(sock.as_raw_fd(), response, MsgFlags::empty())
                .context("Failed to send response to PK request")?;
            log::info!("Responded with {}.", std::str::from_utf8(response)?);
        }
        // Handle other message types from adbd if necessary.
        b"DC" => log::info!("Notified of disconnect for key."),
        b"CK" => log::info!("Notified of successful auth for key."),
        _ => log::warn!("Received unknown command: {cmd:?}"),
    }
    Ok(())
}

// This function is not verifying the key but just returning true.
// For any production system, this must be replaced with an appropriate mechanism to verify if the
// key is authorized.
// TODO(b/430823209): Implement a real verification function.
fn verify_key(_key: String) -> bool {
    true
}
