//! Typed configuration, validated once at startup.

use std::env;
use std::fmt;
use std::net::SocketAddr;

/// Environment variable holding the Postgres connection string.
const DATABASE_URL: &str = "SLIPWAY_API_DATABASE_URL";

/// Fallback for [`DATABASE_URL`], which most Postgres tooling already sets.
const DATABASE_URL_FALLBACK: &str = "DATABASE_URL";

/// Environment variable holding the address to listen on.
const BIND_ADDRESS: &str = "SLIPWAY_API_BIND";

/// Environment variable holding the connection-pool ceiling.
const MAX_CONNECTIONS: &str = "SLIPWAY_API_MAX_CONNECTIONS";

/// Default listen address: loopback only, so an unconfigured run cannot
/// accidentally expose an API with no authentication to a network.
const DEFAULT_BIND_ADDRESS: &str = "127.0.0.1:8080";

/// Default pool ceiling.
const DEFAULT_MAX_CONNECTIONS: u32 = 10;

/// Largest pool this service will open. Beyond this the bottleneck is Postgres's own
/// connection limit, and exceeding that fails requests rather than serving them.
const MAX_ALLOWED_CONNECTIONS: u32 = 200;

/// Why configuration was rejected.
#[derive(Debug, thiserror::Error)]
pub enum ConfigError {
    /// A required variable was absent or empty.
    #[error("{0} must be set")]
    Missing(&'static str),
    /// A variable was present but unusable.
    #[error("{variable} is invalid: {reason}")]
    Invalid {
        /// The variable at fault.
        variable: &'static str,
        /// What was wrong with it.
        reason: String,
    },
}

/// Everything the service needs to start.
///
/// Read and validated before anything is constructed, so a misconfigured service
/// refuses to boot instead of accepting requests and failing the first one — which
/// is much harder to diagnose from the outside.
#[derive(Clone)]
pub struct ApiConfig {
    /// Postgres connection string. Treated as a secret; see the [`fmt::Debug`] impl.
    pub database_url: String,
    /// Address to listen on.
    pub bind_address: SocketAddr,
    /// Connection-pool ceiling.
    pub max_connections: u32,
}

impl ApiConfig {
    /// Reads configuration from the environment.
    ///
    /// # Errors
    ///
    /// [`ConfigError`] when the database URL is missing, the bind address is not a
    /// `host:port`, or the pool ceiling is not a number in `1..=200`.
    pub fn from_env() -> Result<Self, ConfigError> {
        let database_url = read(DATABASE_URL)
            .or_else(|| read(DATABASE_URL_FALLBACK))
            .ok_or(ConfigError::Missing(DATABASE_URL))?;

        let bind_address = read(BIND_ADDRESS)
            .unwrap_or_else(|| DEFAULT_BIND_ADDRESS.to_owned())
            .parse()
            .map_err(|error: std::net::AddrParseError| ConfigError::Invalid {
                variable: BIND_ADDRESS,
                reason: format!("{error}; expected host:port, e.g. {DEFAULT_BIND_ADDRESS}"),
            })?;

        let max_connections = match read(MAX_CONNECTIONS) {
            None => DEFAULT_MAX_CONNECTIONS,
            Some(raw) => {
                raw.parse()
                    .map_err(|error: std::num::ParseIntError| ConfigError::Invalid {
                        variable: MAX_CONNECTIONS,
                        reason: error.to_string(),
                    })?
            }
        };

        if !(1..=MAX_ALLOWED_CONNECTIONS).contains(&max_connections) {
            return Err(ConfigError::Invalid {
                variable: MAX_CONNECTIONS,
                reason: format!("must be between 1 and {MAX_ALLOWED_CONNECTIONS}"),
            });
        }

        Ok(Self {
            database_url,
            bind_address,
            max_connections,
        })
    }
}

impl fmt::Debug for ApiConfig {
    /// Redacts the database URL.
    ///
    /// Written by hand rather than derived because the connection string carries a
    /// password, and a derived `Debug` puts it in every startup log line and every
    /// error report that formats the config.
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("ApiConfig")
            .field("database_url", &"<redacted>")
            .field("bind_address", &self.bind_address)
            .field("max_connections", &self.max_connections)
            .finish()
    }
}

/// Reads a variable, treating whitespace-only as absent — an empty variable in a
/// container spec means "unset", not "set to nothing".
fn read(variable: &'static str) -> Option<String> {
    env::var(variable)
        .ok()
        .map(|value| value.trim().to_owned())
        .filter(|value| !value.is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_database_url_is_redacted_in_debug_output() {
        let config = ApiConfig {
            database_url: "postgres://user:hunter2@localhost/slipway".to_owned(),
            bind_address: DEFAULT_BIND_ADDRESS.parse().unwrap(),
            max_connections: DEFAULT_MAX_CONNECTIONS,
        };

        let rendered = format!("{config:?}");

        assert!(rendered.contains("<redacted>"));
        assert!(!rendered.contains("hunter2"));
    }
}
