mod repository;
mod schema;
mod sqlite;

use std::error::Error;
use std::io;

use crate::utils::config::{DatabaseConfig, DatabaseKind};

#[derive(Debug)]
pub struct Database {
    pub kind: DatabaseKind,
    pub url: String,
}

pub fn connect(config: &DatabaseConfig) -> Result<Database, Box<dyn Error>> {
    match &config.kind {
        DatabaseKind::Sqlite => sqlite::connect(&config.url)?,
        DatabaseKind::Postgres | DatabaseKind::MySql | DatabaseKind::Unknown(_) => {
            return Err(io::Error::new(
                io::ErrorKind::Unsupported,
                format!("database backend is not implemented yet: {:?}", config.kind),
            )
            .into());
        }
    }

    Ok(Database {
        kind: config.kind.clone(),
        url: config.url.clone(),
    })
}
