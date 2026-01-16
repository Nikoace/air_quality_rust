//! Air Quality API Server
//!
//! Main entry point for the air quality API service.

use air_quality::{run_server, Settings};
use tracing::{error, info};
use tracing_subscriber::{fmt, prelude::*, EnvFilter};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Initialize logging
    tracing_subscriber::registry()
        .with(fmt::layer())
        .with(EnvFilter::from_default_env().add_directive(tracing::Level::INFO.into()))
        .init();

    // Load configuration (config.toml first, then environment variables)
    let settings = match Settings::new() {
        Ok(s) => s,
        Err(e) => {
            error!("Failed to load configuration: {}", e);
            anyhow::bail!("Cannot start the program, please check configuration.");
        }
    };

    info!("API service starting...");
    info!("Public ID: {}", settings.qweather.public_id);
    info!("Server port: {}", settings.server.port);

    // Start API server
    run_server(
        settings.qweather.public_id,
        settings.qweather.key_id,
        settings.qweather.private_key,
        settings.qweather.api_host,
        settings.qweather.geo_host,
        settings.server.port,
    )
    .await?;

    Ok(())
}
