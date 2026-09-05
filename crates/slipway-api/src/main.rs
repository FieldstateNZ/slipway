//! The Slipway API binary.

use std::error::Error;
use std::process::ExitCode;

use slipway_api::config::ApiConfig;
use slipway_api::registration::build_api;
use tracing_subscriber::EnvFilter;

/// Starts the service, or reports why it could not start.
///
/// Returns an [`ExitCode`] rather than panicking or using `Result`'s default
/// formatting: a supervisor needs a non-zero exit and one clear line about the cause,
/// not a backtrace. Rust has no `fatal` log level, so an unrecoverable startup problem
/// is logged at `error` and followed by a failing exit code.
#[tokio::main]
async fn main() -> ExitCode {
    init_tracing();

    match serve().await {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            tracing::error!(
                event = "startup.failed",
                error = %error,
                cause = ?error.source(),
                "the service could not start"
            );
            ExitCode::FAILURE
        }
    }
}

/// Reads the configuration, connects, migrates, and serves until shutdown.
async fn serve() -> Result<(), Box<dyn Error>> {
    let config = ApiConfig::from_env()?;

    tracing::info!(
        event = "startup.configured",
        config = ?config,
        "configuration loaded"
    );

    let router = build_api(&config).await?;
    let listener = tokio::net::TcpListener::bind(config.bind_address).await?;

    tracing::info!(
        event = "startup.listening",
        address = %config.bind_address,
        "listening"
    );

    axum::serve(listener, router)
        .with_graceful_shutdown(shutdown_signal())
        .await?;

    Ok(())
}

/// Resolves when the process is asked to stop.
///
/// Graceful shutdown matters here because writes are transactional: letting in-flight
/// requests finish means a rolling deploy cannot interrupt a create-with-steps
/// half-way, which would otherwise leave the caller unsure what landed.
async fn shutdown_signal() {
    if let Err(error) = tokio::signal::ctrl_c().await {
        tracing::error!(
            event = "shutdown.signal_failed",
            error = %error,
            "could not listen for the shutdown signal; shutting down now"
        );
    }

    tracing::info!(event = "shutdown.started", "draining in-flight requests");
}

/// Installs the tracing subscriber.
///
/// Per-crate levels come free from the crate path: `RUST_LOG=info,slipway_api=debug`.
/// Note the underscore — the crate is `slipway-api`, but the tracing target is
/// `slipway_api`, and getting that wrong is the usual reason a filter appears to do
/// nothing.
fn init_tracing() {
    let filter = EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| EnvFilter::new("info,slipway_api=debug"));

    tracing_subscriber::fmt().with_env_filter(filter).init();
}
