use crate::api::response::ApiResponse;
use crate::clients::qweather::QWeatherClient;
use crate::dto::{AirQualityResponse, WeatherNow};
use serde::Deserialize;
use tracing::{error, info};

/// Shared application state
pub struct AppState {
    pub client: QWeatherClient,
}

/// Location information resolved from a query
pub struct LocationInfo {
    pub lat: String,
    pub lon: String,
    pub location_id: String,
}

/// Query parameters for location-based endpoints
#[derive(Deserialize)]
pub struct AirQuery {
    pub location: String,
}

impl AppState {
    /// Resolve location string (name or ID) to location information
    pub async fn resolve_location(&self, location: &str) -> Result<LocationInfo, ApiResponse<()>> {
        let is_id = location.chars().all(|c| c.is_ascii_digit());

        match self.client.lookup_location(location).await {
            Ok(loc_res) if loc_res.code == "200" => {
                if let Some(locations) = loc_res.location {
                    if let Some(first) = locations.first() {
                        if !is_id {
                            info!(
                                "City search successful: query={}, matched={} ({})",
                                location, first.name, first.id
                            );
                        }
                        Ok(LocationInfo {
                            lat: first.lat.clone(),
                            lon: first.lon.clone(),
                            location_id: first.id.clone(),
                        })
                    } else {
                        Err(ApiResponse::<()>::from_error(if is_id {
                            "No matching city ID found".to_string()
                        } else {
                            "No matching city found".to_string()
                        }))
                    }
                } else {
                    Err(ApiResponse::<()>::from_error(if is_id {
                        "No matching city ID found".to_string()
                    } else {
                        "No matching city found".to_string()
                    }))
                }
            }
            _ => Err(ApiResponse::<()>::from_error(if is_id {
                "City ID search failed".to_string()
            } else {
                "City search failed".to_string()
            })),
        }
    }

    /// Get real-time weather data for a location
    pub async fn get_weather_data(
        &self,
        location_info: &LocationInfo,
    ) -> Result<WeatherNow, ApiResponse<()>> {
        let grid_location = format!("{},{}", location_info.lon, location_info.lat);

        match self.client.get_weather_now(&grid_location).await {
            Ok(res) if res.code == "200" => {
                if let Some(now) = res.now {
                    Ok(now)
                } else {
                    Err(ApiResponse::<()>::from_error(
                        "No weather data found".to_string(),
                    ))
                }
            }
            Ok(res) => Err(ApiResponse::<()>::from_error(format!(
                "Weather API error: {}",
                res.code
            ))),
            Err(e) => {
                error!(
                    "Weather request failed: error={}, location_id={}",
                    e, location_info.location_id
                );
                Err(ApiResponse::<()>::from_error(format!(
                    "Weather request failed: {}",
                    e
                )))
            }
        }
    }

    /// Get real-time air quality data for a location
    pub async fn get_air_quality_data(
        &self,
        location_info: &LocationInfo,
    ) -> Result<AirQualityResponse, ApiResponse<()>> {
        match self
            .client
            .get_air_now(&location_info.lat, &location_info.lon)
            .await
        {
            Ok(air_res) => {
                info!(
                    "Air quality fetch successful: location_id={}",
                    location_info.location_id
                );
                Ok(air_res)
            }
            Err(e) => {
                error!(
                    "Air quality request failed: error={}, location_id={}",
                    e, location_info.location_id
                );
                Err(ApiResponse::<()>::from_error(format!(
                    "Air quality request failed: {}",
                    e
                )))
            }
        }
    }
}
