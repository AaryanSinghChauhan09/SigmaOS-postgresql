#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum PostgresError {
    #[error("host cannot be empty")]
    EmptyHost,
    #[error("database name cannot be empty")]
    EmptyDatabase,
    #[error("username cannot be empty")]
    EmptyUsername,
    #[error("host must be an IP address or DNS name")]
    InvalidHost,
    #[error("port must be between 1 and 65535")]
    InvalidPort,
}

/// PostgreSQL connection settings; credentials are not part of this type.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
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
        if !valid_host(&host) {
            return Err(PostgresError::InvalidHost);
        }
        if database.trim().is_empty() {
            return Err(PostgresError::EmptyDatabase);
        }
        let username = username.into();
        if username.trim().is_empty() {
            return Err(PostgresError::EmptyUsername);
        }
        if port == 0 {
            return Err(PostgresError::InvalidPort);
        }
        Ok(Self {
            host,
            port,
            database,
            username,
            ssl_mode: SslMode::Prefer,
            connect_timeout_secs: 10,
        })
    }

    /// Builds a libpq URI without embedding credentials.
    ///
    /// libpq reads `PGPASSWORD` from the process environment if authentication
    /// requires a password.
    pub fn to_dsn(&self) -> String {
        let ssl = match self.ssl_mode {
            SslMode::Disable => "disable",
            SslMode::Prefer => "prefer",
            SslMode::Require => "require",
            SslMode::VerifyFull => "verify-full",
        };
        format!(
            "postgresql://{}@{}:{}/{}?sslmode={}&connect_timeout={}",
            percent_encode(&self.username),
            uri_host(&self.host),
            self.port,
            percent_encode(&self.database),
            ssl,
            self.connect_timeout_secs
        )
    }

    /// Returns a JDBC URL for tooling compatibility.
    pub fn to_jdbc_url(&self) -> String {
        format!(
            "jdbc:postgresql://{}:{}/{}",
            uri_host(&self.host),
            self.port,
            percent_encode(&self.database)
        )
    }

    /// Validate configurations loaded from disk or constructed directly.
    pub fn validate(&self) -> Result<(), PostgresError> {
        if self.host.trim().is_empty() {
            return Err(PostgresError::EmptyHost);
        }
        if !valid_host(&self.host) {
            return Err(PostgresError::InvalidHost);
        }
        if self.database.trim().is_empty() {
            return Err(PostgresError::EmptyDatabase);
        }
        if self.username.trim().is_empty() {
            return Err(PostgresError::EmptyUsername);
        }
        if self.port == 0 {
            return Err(PostgresError::InvalidPort);
        }
        Ok(())
    }
}

fn valid_host(host: &str) -> bool {
    if host.parse::<std::net::IpAddr>().is_ok() {
        return true;
    }
    if host.len() > 253 || host.trim() != host || host.is_empty() {
        return false;
    }
    host.split('.').all(|label| {
        !label.is_empty()
            && label.len() <= 63
            && label.as_bytes()[0].is_ascii_alphanumeric()
            && label.as_bytes()[label.len() - 1].is_ascii_alphanumeric()
            && label
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
    })
}

fn uri_host(host: &str) -> String {
    if host.parse::<std::net::Ipv6Addr>().is_ok() {
        format!("[{host}]")
    } else {
        percent_encode(host)
    }
}

fn percent_encode(value: &str) -> String {
    let mut encoded = String::with_capacity(value.len());
    for byte in value.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'.' | b'_' | b'~') {
            encoded.push(char::from(byte));
        } else {
            encoded.push('%');
            encoded.push(char::from(b"0123456789ABCDEF"[(byte >> 4) as usize]));
            encoded.push(char::from(b"0123456789ABCDEF"[(byte & 0x0f) as usize]));
        }
    }
    encoded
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
        assert!(dsn.starts_with("postgresql://sigma@"));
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

    #[test]
    fn test_empty_database_rejected() {
        // Arrange / Act
        let result = PostgresConfig::new("host", 5432, "  ", "user");

        // Assert
        assert_eq!(result, Err(PostgresError::EmptyDatabase));
    }

    #[test]
    fn test_invalid_port_zero() {
        // Arrange / Act
        let result = PostgresConfig::new("host", 0, "db", "user");

        // Assert
        assert_eq!(result, Err(PostgresError::InvalidPort));
    }

    #[test]
    fn test_ssl_modes() {
        // Arrange
        let mut cfg = PostgresConfig::new("host", 5432, "db", "user").unwrap();

        // Act / Assert
        cfg.ssl_mode = SslMode::Disable;
        assert!(cfg.to_dsn().contains("sslmode=disable"));

        cfg.ssl_mode = SslMode::Prefer;
        assert!(cfg.to_dsn().contains("sslmode=prefer"));

        cfg.ssl_mode = SslMode::Require;
        assert!(cfg.to_dsn().contains("sslmode=require"));

        cfg.ssl_mode = SslMode::VerifyFull;
        assert!(cfg.to_dsn().contains("sslmode=verify-full"));
    }

    #[test]
    fn test_custom_timeout() {
        // Arrange
        let mut cfg = PostgresConfig::new("host", 5432, "db", "user").unwrap();
        cfg.connect_timeout_secs = 30;

        // Act
        let dsn = cfg.to_dsn();

        // Assert
        assert!(dsn.contains("connect_timeout=30"));
    }

    #[test]
    fn test_default_timeout() {
        // Arrange
        let cfg = PostgresConfig::new("host", 5432, "db", "user").unwrap();

        // Act
        let dsn = cfg.to_dsn();

        // Assert
        assert!(dsn.contains("connect_timeout=10"));
    }

    #[test]
    fn test_dsn_omits_password() {
        // Arrange
        let cfg = PostgresConfig::new("host", 5432, "db", "user").unwrap();

        // Act
        let dsn = cfg.to_dsn();

        // Assert
        assert_eq!(
            dsn,
            "postgresql://user@host:5432/db?sslmode=prefer&connect_timeout=10"
        );
        assert!(!dsn.contains("password"));
    }

    #[test]
    fn test_dsn_percent_encodes_uri_parts_aaa() {
        // Arrange
        let cfg = PostgresConfig::new("db.local", 5432, "sales?2026", "user/name").unwrap();

        // Act
        let dsn = cfg.to_dsn();

        // Assert
        assert!(dsn.contains("user%2Fname@"));
        assert!(dsn.contains("/sales%3F2026?"));
    }

    #[test]
    fn test_ipv6_host_is_bracketed() {
        // Arrange
        let cfg = PostgresConfig::new("2001:db8::1", 5432, "db", "user").unwrap();

        // Act
        let dsn = cfg.to_dsn();

        // Assert
        assert!(dsn.starts_with("postgresql://user@[2001:db8::1]:5432/"));
    }

    #[test]
    fn test_invalid_host_authority_rejected() {
        // Arrange / Act
        let result = PostgresConfig::new("db.example/path", 5432, "db", "user");

        // Assert
        assert_eq!(result, Err(PostgresError::InvalidHost));
    }

    #[test]
    fn test_empty_username_rejected() {
        // Arrange / Act
        let result = PostgresConfig::new("host", 5432, "db", " ");

        // Assert
        assert_eq!(result, Err(PostgresError::EmptyUsername));
    }

    #[test]
    fn test_jdbc_url_different_host() {
        // Arrange
        let cfg =
            PostgresConfig::new("remote.db.example.com", 5433, "production", "admin").unwrap();

        // Act
        let jdbc = cfg.to_jdbc_url();

        // Assert
        assert_eq!(
            jdbc,
            "jdbc:postgresql://remote.db.example.com:5433/production"
        );
    }
}
