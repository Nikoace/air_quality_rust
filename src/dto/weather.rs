use serde::{Deserialize, Serialize};

/// Grid weather now response
#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WeatherNowResponse {
    /// API status code
    pub code: String,
    /// Last update time for the current API
    pub update_time: Option<String>,
    /// Responsive page URL for embedding
    pub fx_link: Option<String>,
    /// Real-time weather data
    pub now: Option<WeatherNow>,
    /// Data source and license information
    pub refer: Option<crate::dto::Refer>,
}

/// Real-time weather data details
#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WeatherNow {
    /// Observation time
    pub obs_time: Option<String>,
    /// Temperature (default: Celsius)
    pub temp: Option<String>,
    /// Weather icon code
    pub icon: Option<String>,
    /// Weather condition description
    pub text: Option<String>,
    /// Wind direction in 360 degrees
    pub wind360: Option<String>,
    /// Wind direction
    pub wind_dir: Option<String>,
    /// Wind scale level
    pub wind_scale: Option<String>,
    /// Wind speed (km/h)
    pub wind_speed: Option<String>,
    /// Relative humidity (%)
    pub humidity: Option<String>,
    /// Precipitation in last hour (mm)
    pub precip: Option<String>,
    /// Atmospheric pressure (hPa)
    pub pressure: Option<String>,
    /// Cloud cover (%)
    pub cloud: Option<String>,
    /// Dew point temperature
    pub dew: Option<String>,
}
