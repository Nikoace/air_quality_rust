use air_quality::{run_server, Settings};
use tracing::{info, error};
use tracing_subscriber::{fmt, prelude::*, EnvFilter};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // 初始化日志
    tracing_subscriber::registry()
        .with(fmt::layer())
        .with(EnvFilter::from_default_env().add_directive(tracing::Level::INFO.into()))
        .init();

    // 加载配置 (优先 config.toml，其次环境变量)
    let settings = match Settings::new() {
        Ok(s) => s,
        Err(e) => {
            error!("加载配置失败: {}", e);
            anyhow::bail!("程序无法启动，请检查配置。");
        }
    };

    info!("API 服务正在启动...");
    info!("Public ID: {}", settings.qweather.public_id);
    info!("服务器端口: {}", settings.server.port);

    // 启动 API 服务器
    run_server(
        settings.qweather.public_id,
        settings.qweather.key_id,
        settings.qweather.private_key,
        settings.qweather.api_host,
        settings.qweather.geo_host,
        settings.server.port,
    ).await?;

    Ok(())
}
