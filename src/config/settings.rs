use config::{Config, ConfigError, Environment, File};
use serde::Deserialize;

/// QWeather API settings
#[derive(Debug, Deserialize, Clone)]
pub struct QWeatherSettings {
    pub public_id: String,
    pub key_id: String,
    pub private_key: String,
    pub api_host: String,
    pub geo_host: String,
}

/// Server settings
#[derive(Debug, Deserialize, Clone)]
pub struct ServerSettings {
    pub port: u16,
}

/// Application settings
#[derive(Debug, Deserialize, Clone)]
pub struct Settings {
    pub qweather: QWeatherSettings,
    pub server: ServerSettings,
}

impl Settings {
    /// Load settings from config files and environment variables
    pub fn new() -> Result<Self, ConfigError> {
        let port = std::env::var("PORT")
            .unwrap_or_else(|_| "3000".to_string())
            .parse::<u16>()
            .unwrap_or(3000);

        let mut builder = Config::builder()
            // Default configuration
            .set_default("server.port", port)?
            .set_default("qweather.api_host", "devapi.qweather.com")?
            .set_default("qweather.geo_host", "geoapi.qweather.com")?
            // Load config.toml (if exists)
            .add_source(File::with_name("config").required(false))
            // Load environment variables (supports QWEATHER__QWEATHER__PUBLIC_ID nested structure)
            .add_source(Environment::default().separator("__"));

        // Manually handle QWEATHER_PUBLIC_ID and QWEATHER_PRIVATE_KEY for simpler naming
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
