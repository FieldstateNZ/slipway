//! The composition root: connect, migrate, wire, return a router.

use sqlx::postgres::PgPoolOptions;
use sqlx::PgPool;

use crate::config::{ApiConfig, ConfigError};
use crate::routes::api_routes;

/// The migrations embedded in the binary at compile time.
///
/// Embedded rather than read from disk at run time, so a deployed binary carries
/// exactly the schema it was built against and cannot be pointed at a stale
/// `migrations/` directory.
static MIGRATIONS: sqlx::migrate::Migrator = sqlx::migrate!("./migrations");

/// Shared state handed to every handler.
///
/// A struct with one field rather than a bare `PgPool`, so adding a second dependency
/// later does not touch eighteen handler signatures. `PgPool` is itself an `Arc`
/// internally, so cloning this per request is cheap.
#[derive(Debug, Clone)]
pub struct ApiState {
    /// The Postgres connection pool.
    pub pool: PgPool,
}

/// Why the service could not start.
#[derive(Debug, thiserror::Error)]
pub enum StartupError {
    /// Configuration was missing or unusable.
    #[error(transparent)]
    Config(#[from] ConfigError),
    /// The database could not be reached.
    #[error("could not connect to the database")]
    Connect(#[source] sqlx::Error),
    /// Migrations could not be applied.
    #[error("could not apply migrations")]
    Migrate(#[source] sqlx::migrate::MigrateError),
}

/// Connects to Postgres and brings the schema up to date.
///
/// Migrations run at startup rather than as a separate deploy step: this service owns
/// its schema outright, and a binary that has connected has by definition already
/// applied everything it needs. `sqlx`'s migrator takes an advisory lock, so several
/// instances starting at once is safe — one migrates, the rest wait.
///
/// # Errors
///
/// [`StartupError::Connect`] or [`StartupError::Migrate`].
pub async fn connect(config: &ApiConfig) -> Result<PgPool, StartupError> {
    let pool = PgPoolOptions::new()
        .max_connections(config.max_connections)
        .connect(&config.database_url)
        .await
        .map_err(StartupError::Connect)?;

    MIGRATIONS.run(&pool).await.map_err(StartupError::Migrate)?;

    Ok(pool)
}

/// Builds the whole application: connect, migrate, wire the router.
///
/// The one entry point used by both `main` and the integration tests, so what the
/// tests drive is the real router with the real middleware, not an approximation
/// assembled a second way.
///
/// # Errors
///
/// [`StartupError`] when the database cannot be reached or migrated.
pub async fn build_api(config: &ApiConfig) -> Result<axum::Router, StartupError> {
    let pool = connect(config).await?;

    Ok(api_routes(ApiState { pool }))
}
