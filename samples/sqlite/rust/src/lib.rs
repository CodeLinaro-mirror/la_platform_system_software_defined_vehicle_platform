// Copyright 2024 Google LLC

//! Example of the service bundle shared library that uses SQLite written in Rust.
//!
//!
//! Developers should implement [sdv_lifecycle_client::service_bundle::ServiceBundle] trait and
//! register it by calling a [sdv_lifecycle_client::register_service_bundle] macro. This macro
//! generates C API that is later called when this shared library is dynamically loaded.
//!
//! NOT FOR PRODUCTION USE

mod sqlite_sample_service_bundle;
mod user_repository;

use crate::sqlite_sample_service_bundle::SQliteSampleServiceBundle;
use sdv_lifecycle_client::register_service_bundle;

// Registers service bundle to receive lifecycle events.
register_service_bundle!(SQliteSampleServiceBundle);
