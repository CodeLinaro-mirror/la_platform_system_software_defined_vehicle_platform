// Copyright 2024 Google LLC

use crate::user_repository::{User, UserRepository};
use anyhow::{Context, Result};
use log::{error, info, warn};
use rusqlite::Connection;
use sdv_comms::ContextRef;
use sdv_lifecycle_client::service_bundle::ServiceBundle;
use std::sync::{Arc, Mutex};

const DATABASE_PATH: &str = "/data/service_bundle_data/rust.sqlite.db";

/// Sample implementation of the [sdv_lifecycle_client::service_bundle::ServiceBundle] interface.
pub struct SQliteSampleServiceBundle {}

impl ServiceBundle for SQliteSampleServiceBundle {
    /// Creates new instance of the service bundle.
    /// The context object is the single entry point for SDV comms stack APIs, which is unused in
    /// this sample
    fn new(_: ContextRef) -> SQliteSampleServiceBundle {
        info!("SQliteSampleServiceBundle::new() called");
        SQliteSampleServiceBundle {}
    }

    fn on_start(&mut self) {
        match execute_sample_database_operations() {
            Ok(()) => (),
            Err(e) => error!("Error while running SQLite sample operations: {e}"),
        }
    }

    fn on_stop(&mut self) {
        info!("SQliteSampleServiceBundle::on_stop() called");
    }
}

impl Drop for SQliteSampleServiceBundle {
    fn drop(&mut self) {
        info!("SQliteSampleServiceBundle::drop() called");
    }
}

fn add_user_with_logging(user_repository: &UserRepository, user: &User) -> Result<()> {
    let inserted = user_repository.add_user(user)?;
    if !inserted {
        warn!(
            "User with name {0} wasn't added: user with id {1} already exists",
            user.name, user.id
        );
    }
    Ok(())
}

fn execute_sample_database_operations() -> Result<()> {
    info!("Creating or opening database at {DATABASE_PATH}...");
    let db_connection = Arc::new(Mutex::new(
        Connection::open(DATABASE_PATH).context("Failed to initialize SQLite connection.")?,
    ));
    let user_repository = UserRepository::new(db_connection)?;
    add_user_with_logging(&user_repository, &User { id: 1, name: "Monsieur Durand".to_string() })?;
    add_user_with_logging(&user_repository, &User { id: 2, name: "Erika Mustermann".to_string() })?;
    add_user_with_logging(&user_repository, &User { id: 3, name: "John Doe".to_string() })?;
    let users = user_repository.list()?;
    info!("Users stored in the database: {users:?}");
    Ok(())
}
