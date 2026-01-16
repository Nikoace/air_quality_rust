//! API server setup
//!
//! This module contains the server initialization and routing configuration.

use crate::api::handlers::{get_air_quality, get_sports_suitability, get_weather};
use crate::api::state::AppState;
use crate::clients::qweather::QWeatherClient;
use axum::{routing::get, Router};
use std::sync::Arc;
use tracing::info;

/// Start the API server
pub async fn run_server(
    public_id: String,
    key_id: String,
    private_key: String,
    api_host: String,
    geo_host: String,
    port: u16,
) -> anyhow::Result<()> {
    let client = QWeatherClient::new(public_id, key_id, private_key, api_host, geo_host);
    let state = Arc::new(AppState { client });

    let app = Router::new()
        .route("/air", get(get_air_quality))
        .route("/weather", get(get_weather))
        .route("/sports", get(get_sports_suitability))
        .layer(tower_http::trace::TraceLayer::new_for_http())
        .with_state(state);

    let listener = tokio::net::TcpListener::bind(format!("0.0.0.0:{}", port)).await?;
    info!("API server started, listening on port: {}", port);
    info!("Example: http://localhost:{}/air?location=Beijing", port);

    axum::serve(listener, app).await?;
    Ok(())
}
