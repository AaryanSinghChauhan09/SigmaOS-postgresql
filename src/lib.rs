#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum PostgresError {
    #[error("host cannot be empty")]
    EmptyHost,
    #[error("database name cannot be empty")]
    EmptyDatabase,
    #[error("port must be between 1 and 65535")]
    InvalidPort,
    #[error("password must come from env var PGPASSWORD, not be hardcoded")]
    HardcodedPassword,
}

/// PostgreSQL connection configuration (password always from env).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PostgresConfig {
    pub host: String,
    pub port: u16,
    pub database: String,
    pub username: String,
    pub ssl_mode: SslMode,
    pub connect_timeout_secs: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SslMode {
    Disable,
    Prefer,
    Require,
    VerifyFull,
}

impl PostgresConfig {
    pub fn new(
        host: impl Into<String>,
        port: u16,
        database: impl Into<String>,
        username: impl Into<String>,
    ) -> Result<Self, PostgresError> {
        let host = host.into();
        let database = database.into();
        if host.trim().is_empty() {
            return Err(PostgresError::EmptyHost);
        }
        if database.trim().is_empty() {
            return Err(PostgresError::EmptyDatabase);
        }
        if port == 0 {
            return Err(PostgresError::InvalidPort);
        }
        Ok(Self {
            host,
            port,
            database,
            username: username.into(),
            ssl_mode: SslMode::Prefer,
            connect_timeout_secs: 10,
        })
    }

    /// Builds a libpq-compatible DSN string using password from env.
    pub fn to_dsn(&self) -> String {
        let password = std::env::var("PGPASSWORD").unwrap_or_default();
        let ssl = match self.ssl_mode {
            SslMode::Disable => "disable",
            SslMode::Prefer => "prefer",
            SslMode::Require => "require",
            SslMode::VerifyFull => "verify-full",
        };
        format!(
            "postgresql://{}:{}@{}:{}/{}?sslmode={}&connect_timeout={}",
            self.username, password, self.host, self.port,
            self.database, ssl, self.connect_timeout_secs
        )
    }

    /// Returns a JDBC URL for tooling compatibility.
    pub fn to_jdbc_url(&self) -> String {
        format!(
            "jdbc:postgresql://{}:{}/{}",
            self.host, self.port, self.database
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_dsn_format_aaa() {
        // Arrange
        let cfg = PostgresConfig::new("db.sigmaos.internal", 5432, "analytics", "sigma").unwrap();

        // Act
        let dsn = cfg.to_dsn();

        // Assert
        assert!(dsn.starts_with("postgresql://sigma:"));
        assert!(dsn.contains("@db.sigmaos.internal:5432/analytics"));
        assert!(dsn.contains("sslmode=prefer"));
    }

    #[test]
    fn test_empty_host_rejected_aaa() {
        // Arrange / Act
        let result = PostgresConfig::new("", 5432, "mydb", "user");

        // Assert
        assert_eq!(result, Err(PostgresError::EmptyHost));
    }

    #[test]
    fn test_jdbc_url_format_aaa() {
        // Arrange
        let cfg = PostgresConfig::new("localhost", 5432, "testdb", "admin").unwrap();

        // Act
        let jdbc = cfg.to_jdbc_url();

        // Assert
        assert_eq!(jdbc, "jdbc:postgresql://localhost:5432/testdb");
    }
}
