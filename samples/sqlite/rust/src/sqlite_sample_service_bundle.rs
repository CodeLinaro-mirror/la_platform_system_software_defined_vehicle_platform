// Copyright 2024 Google LLC

//! Sample Service Bundle that uses SQLite for storage.
//!
//! NOT FOR PRODUCTION USE

use crate::user_repository::{User, UserRepository};
use anyhow::{Context, Result};
use log::{error, info, warn};
use rusqlite::Connection;
use sdv_comms::id::ServiceFqin;
use sdv_comms::ContextRef;
use sdv_lifecycle_client::service_bundle::ServiceBundle;
use std::path::{Path, PathBuf};
use std::str::FromStr;
use std::sync::{Arc, Mutex};

/// Sample implementation of the [sdv_lifecycle_client::service_bundle::ServiceBundle] interface.
pub struct SQliteSampleServiceBundle {
    database_path: Option<PathBuf>,
}

impl ServiceBundle for SQliteSampleServiceBundle {
    /// Creates new instance of the service bundle.
    /// The context object is the single entry point for SDV comms stack APIs, which is unused in
    /// this sample
    fn new(context: ContextRef) -> SQliteSampleServiceBundle {
        info!("SQliteSampleServiceBundle::new() called");
        let database_path = get_service_bundle_data_dir_path(context.get_self_fqin())
            .inspect_err(|e| error!("Error while constructing bundle data path: {e:#?}"))
            .ok()
            .map(|path| path.join("sqlite.db"));
        SQliteSampleServiceBundle { database_path }
    }

    fn on_start(&mut self) {
        if let Some(database_path) = self.database_path.as_deref() {
            if let Err(e) = execute_sample_database_operations(database_path) {
                error!("Error while running SQLite sample operations: {e:#?}");
            }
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

// TODO: b/381209295 - Use the API for determining a service bundle's data directory once available
fn get_service_bundle_data_dir_path(fqin: ServiceFqin) -> Result<PathBuf> {
    PathBuf::from_str(&format!(
        "/data/service_bundle_data/{}/{}",
        fqin.get_sdv_package_name(),
        fqin.get_service_bundle_name(),
    ))
    .context("could not construct service bundle data dir path")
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

fn execute_sample_database_operations(database_path: &Path) -> Result<()> {
    info!("Creating or opening database at {database_path:?}...");
    let db_connection = Arc::new(Mutex::new(
        Connection::open(database_path).context("Failed to initialize SQLite connection.")?,
    ));
    let user_repository = UserRepository::new(db_connection)?;
    add_user_with_logging(&user_repository, &User { id: 1, name: "Monsieur Durand".to_string() })?;
    add_user_with_logging(&user_repository, &User { id: 2, name: "Erika Mustermann".to_string() })?;
    add_user_with_logging(&user_repository, &User { id: 3, name: "John Doe".to_string() })?;
    let users = user_repository.list()?;
    info!("Users stored in the database: {users:?}");
    Ok(())
}
