//! QWeather API client
//!
//! This module provides a client for interacting with the QWeather (HeFeng Weather) API.

use crate::auth::AuthManager;
use crate::dto::{AirQualityResponse, LocationResponse, WeatherNowResponse};
use crate::error::AppError;
use reqwest::header::{HeaderMap, HeaderValue, AUTHORIZATION};
use tracing::{debug, error};

/// QWeather API client
pub struct QWeatherClient {
    auth: AuthManager,
    client: reqwest::Client,
    api_host: String,
    geo_host: String,
}

impl QWeatherClient {
    /// Create a new QWeather client
    pub fn new(
        public_id: String,
        key_id: String,
        private_key: String,
        api_host: String,
        geo_host: String,
    ) -> Self {
        Self {
            auth: AuthManager::new(public_id, key_id, private_key),
            client: reqwest::Client::new(),
            api_host,
            geo_host,
        }
    }

    /// Look up city by name or ID
    pub async fn lookup_location(&self, location: &str) -> Result<LocationResponse, AppError> {
        let token = self.auth.generate_jwt()?;
        let url = format!(
            "https://{}/geo/v2/city/lookup?location={}",
            self.geo_host, location
        );

        self.send_request(url, token).await
    }

    /// Get real-time air quality data
    pub async fn get_air_now(&self, lat: &str, lon: &str) -> Result<AirQualityResponse, AppError> {
        let token = self.auth.generate_jwt()?;
        let url = format!(
            "https://{}/airquality/v1/current/{}/{}",
            self.api_host, lat, lon
        );

        self.send_request(url, token).await
    }

    /// Get real-time weather (Grid Weather Now)
    pub async fn get_weather_now(&self, location: &str) -> Result<WeatherNowResponse, AppError> {
        let token = self.auth.generate_jwt()?;
        // Endpoint: /v7/grid-weather/now
        // Based on docs: https://dev.qweather.com/docs/api/weather/grid-weather-now/
        let url = format!(
            "https://{}/v7/grid-weather/now?location={}",
            self.api_host, location
        );

        self.send_request(url, token).await
    }

    /// Send authenticated request to QWeather API
    async fn send_request<T: serde::de::DeserializeOwned>(
        &self,
        url: String,
        token: String,
    ) -> Result<T, AppError> {
        let mut headers = HeaderMap::new();
        headers.insert(
            AUTHORIZATION,
            HeaderValue::from_str(&format!("Bearer {}", token))?,
        );

        debug!("Sending request to: {}", url);
        let response = self
            .client
            .get(url.clone())
            .headers(headers)
            .send()
            .await
            .map_err(AppError::NetworkError)?;

        let status = response.status();
        if !status.is_success() {
            let body = response.text().await.unwrap_or_default();
            error!(
                "API request failed: status={}, body={}, url={}",
                status, body, url
            );
            return Err(AppError::ApiRequestFailed(status, body));
        }

        let body = response.text().await.map_err(AppError::NetworkError)?;
        debug!("Received response: status={}, body={}", status, body);

        let data = serde_json::from_str(&body).map_err(AppError::JsonError)?;
        Ok(data)
    }
}
