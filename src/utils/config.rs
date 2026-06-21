use std::env;

const DEFAULT_ENVIRONMENT: &str = "development";
const DEFAULT_DATABASE_URL: &str = "sqlite://data/sana.db";
const DEFAULT_LOG_LEVEL: &str = "info";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppConfig {
    pub environment: String,
    pub database: DatabaseConfig,
    pub log_level: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DatabaseConfig {
    pub url: String,
    pub kind: DatabaseKind,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DatabaseKind {
    Sqlite,
    Postgres,
    MySql,
    Unknown(String),
}

impl AppConfig {
    pub fn from_env() -> Self {
        dotenvy::dotenv().ok();

        Self::from_values(
            env_value("SANA_ENV", DEFAULT_ENVIRONMENT),
            env_value("SANA_DATABASE_URL", DEFAULT_DATABASE_URL),
            env_value("SANA_LOG_LEVEL", DEFAULT_LOG_LEVEL),
        )
    }

    fn from_values(environment: String, database_url: String, log_level: String) -> Self {
        Self {
            environment,
            database: DatabaseConfig {
                kind: DatabaseKind::from_url(&database_url),
                url: database_url,
            },
            log_level,
        }
    }
}

impl DatabaseKind {
    fn from_url(url: &str) -> Self {
        let scheme = url.split_once(':').map(|(scheme, _)| scheme).unwrap_or(url);

        match scheme {
            "sqlite" => Self::Sqlite,
            "postgres" | "postgresql" => Self::Postgres,
            "mysql" | "mariadb" => Self::MySql,
            other => Self::Unknown(other.to_owned()),
        }
    }
}

fn env_value(key: &str, default: &str) -> String {
    env::var(key).unwrap_or_else(|_| default.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_default_config() {
        let config = AppConfig::from_values(
            DEFAULT_ENVIRONMENT.to_owned(),
            DEFAULT_DATABASE_URL.to_owned(),
            DEFAULT_LOG_LEVEL.to_owned(),
        );

        assert_eq!(config.environment, "development");
        assert_eq!(config.log_level, "info");
        assert_eq!(config.database.url, "sqlite://data/sana.db");
        assert_eq!(config.database.kind, DatabaseKind::Sqlite);
    }

    #[test]
    fn detects_database_kind_from_url() {
        let config = AppConfig::from_values(
            "test".to_owned(),
            "postgres://user:password@localhost:5432/sana".to_owned(),
            "debug".to_owned(),
        );

        assert_eq!(config.environment, "test");
        assert_eq!(config.log_level, "debug");
        assert_eq!(config.database.kind, DatabaseKind::Postgres);
    }
}
