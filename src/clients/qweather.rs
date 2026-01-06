use crate::auth::AuthManager;
use crate::error::AppError;
use crate::models::{AirQualityResponse, LocationResponse, WeatherNowResponse};
use reqwest::header::{HeaderMap, HeaderValue, AUTHORIZATION};
use tracing::{debug, error};

pub struct QWeatherClient {
    auth: AuthManager,
    client: reqwest::Client,
    api_host: String,
    geo_host: String,
}

impl QWeatherClient {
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

    /// 通过城市名称搜索城市 ID
    pub async fn lookup_location(&self, location: &str) -> Result<LocationResponse, AppError> {
        let token = self.auth.generate_jwt()?;
        let url = format!(
            "https://{}/geo/v2/city/lookup?location={}",
            self.geo_host, location
        );

        self.send_request(url, token).await
    }

    /// 获取实时空气质量数据
    pub async fn get_air_now(&self, lat: &str, lon: &str) -> Result<AirQualityResponse, AppError> {
        let token = self.auth.generate_jwt()?;
        let url = format!(
            "https://{}/airquality/v1/current/{}/{}",
            self.api_host, lat, lon
        );

        self.send_request(url, token).await
    }

    /// 获取实时天气 (Grid Weather Now)
    pub async fn get_weather_now(&self, location: &str) -> Result<WeatherNowResponse, AppError> {
        let token = self.auth.generate_jwt()?;
        // Endpoint: /v7/grid-weather/now
        // The API actually defines /v7/grid-weather/now under api.qweather.com for paid/dev but dev version often uses standard endpoints.
        // Based on docs: https://dev.qweather.com/docs/api/weather/grid-weather-now/
        // URL path: /v7/grid-weather/now
        // Host should be the api_host (likely devapi.qweather.com or similar configured in host)
        let url = format!(
            "https://{}/v7/grid-weather/now?location={}",
            self.api_host, location
        );

        self.send_request(url, token).await
    }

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

        debug!("发送请求至: {}", url);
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
                "API 请求失败: status={}, body={}, url={}",
                status, body, url
            );
            return Err(AppError::ApiRequestFailed(status, body));
        }

        let body = response.text().await.map_err(AppError::NetworkError)?;
        debug!("收到响应: status={}, body={}", status, body);

        let data = serde_json::from_str(&body).map_err(AppError::JsonError)?;
        Ok(data)
    }
}
