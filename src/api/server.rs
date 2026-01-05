use axum::{
    routing::get,
    Router,
};
use tracing::info;
use std::sync::Arc;
use crate::clients::qweather::QWeatherClient;
use crate::api::handlers::{get_air_quality, AppState};

/// 启动 API 服务器
pub async fn run_server(public_id: String, key_id: String, private_key: String, api_host: String, geo_host: String, port: u16) -> anyhow::Result<()> {
    let client = QWeatherClient::new(public_id, key_id, private_key, api_host, geo_host);
    let state = Arc::new(AppState { client });

    let app = Router::new()
        .route("/air", get(get_air_quality))
        .layer(tower_http::trace::TraceLayer::new_for_http())
        .with_state(state);

    let listener = tokio::net::TcpListener::bind(format!("0.0.0.0:{}", port)).await?;
    info!("API 服务器已启动，监听端口: {}", port);
    info!("访问示例: http://localhost:{}/air?location=北京", port);
    
    axum::serve(listener, app).await?;
    Ok(())
}
