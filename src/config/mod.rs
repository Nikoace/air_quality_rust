use config::{Config, ConfigError, Environment, File};
use serde::Deserialize;

#[derive(Debug, Deserialize, Clone)]
pub struct QWeatherSettings {
    pub public_id: String,
    pub key_id: String,
    pub private_key: String,
    pub api_host: String,
    pub geo_host: String,
}

#[derive(Debug, Deserialize, Clone)]
pub struct ServerSettings {
    pub port: u16,
}

#[derive(Debug, Deserialize, Clone)]
pub struct Settings {
    pub qweather: QWeatherSettings,
    pub server: ServerSettings,
}

impl Settings {
    pub fn new() -> Result<Self, ConfigError> {
        let port = std::env::var("PORT")
            .unwrap_or_else(|_| "3000".to_string())
            .parse::<u16>()
            .unwrap_or(3000);

        let mut builder = Config::builder()
            // 默认配置
            .set_default("server.port", port)?
            .set_default("qweather.api_host", "devapi.qweather.com")?
            .set_default("qweather.geo_host", "geoapi.qweather.com")?
            // 加载 config.toml (如果存在)
            .add_source(File::with_name("config").required(false))
            // 加载环境变量 (支持 QWEATHER__QWEATHER__PUBLIC_ID 等嵌套结构)
            .add_source(Environment::default().separator("__"));

        // 手动处理 QWEATHER_PUBLIC_ID 和 QWEATHER_PRIVATE_KEY 以保持简洁的命名
        if let Ok(id) = std::env::var("QWEATHER_PUBLIC_ID") {
            builder = builder.set_override("qweather.public_id", id)?;
        }
        if let Ok(key) = std::env::var("QWEATHER_PRIVATE_KEY") {
            builder = builder.set_override("qweather.private_key", key)?;
        }

        let s = builder.build()?;
        s.try_deserialize()
    }
}
