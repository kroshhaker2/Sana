mod cli;
mod core;
mod db;
mod models;
mod morphology;
mod services;
mod utils;

use std::error::Error;

use utils::config::AppConfig;

fn main() -> Result<(), Box<dyn Error>> {
    let config = AppConfig::from_env();
    let database = db::connect(&config.database)?;

    println!(
        "Sana started: env={}, db={:?}, url={}",
        config.environment, database.kind, database.url
    );

    Ok(())
}
