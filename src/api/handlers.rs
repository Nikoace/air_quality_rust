//! HTTP request handlers
//!
//! This module contains the HTTP handler functions for the API endpoints.

use crate::api::response::{AirData, ApiResponse};
use crate::api::state::{AirQuery, AppState};
use crate::domain::SuitabilityResult;
use crate::dto::WeatherNow;
use crate::services::assess_sport_suitability;
use axum::{
    extract::{Query, State},
    Json,
};
use std::sync::Arc;
use tracing::{debug, info, warn};

/// Get air quality handler
///
/// Returns air quality data for the specified location.
///
/// # Parameters
///
/// * `state` - Shared application state containing QWeatherClient
/// * `query` - Query parameters containing `location` (city name or ID)
///
/// # Returns
///
/// JSON `ApiResponse` with `AirData` in the `data` field.
///
/// # Example
///
/// GET /air?location=Beijing
/// GET /air?location=101010100
pub async fn get_air_quality(
    State(state): State<Arc<AppState>>,
    Query(query): Query<AirQuery>,
) -> Json<ApiResponse<AirData>> {
    debug!("Received request: location={}", query.location);

    // 1. Get location information (coordinates)
    let location_info = match state.resolve_location(&query.location).await {
        Ok(info) => info,
        Err(err) => return Json(err.cast_error()),
    };

    debug!(
        "Fetching weather data: location_id={}, lat={}, lon={}",
        location_info.location_id, location_info.lat, location_info.lon
    );

    // 2. Get real-time air quality
    let air_res = match state.get_air_quality_data(&location_info).await {
        Ok(res) => res,
        Err(err) => return Json(err.cast_error()),
    };

    // Find US EPA standard data
    let us_index = air_res
        .indexes
        .as_ref()
        .and_then(|indexes| indexes.iter().find(|i| i.code == "us-epa"));

    if let Some(idx) = us_index {
        info!(
            "Air quality data fetch successful: location_id={}, us_aqi={:?}",
            location_info.location_id, idx.aqi
        );
        Json(ApiResponse::success(AirData {
            location_id: location_info.location_id,
            us_aqi: idx.aqi,
            us_level: idx.level.clone(),
            us_category: idx.category.clone(),
            primary_pollutant: idx.primary_pollutant.as_ref().map(|p| p.name.clone()),
        }))
    } else if let Some(first_idx) = air_res.indexes.as_ref().and_then(|i| i.first()) {
        info!(
            "US EPA data not found, using default data: {}, aqi={:?}",
            first_idx.name, first_idx.aqi
        );
        Json(ApiResponse::success(AirData {
            location_id: location_info.location_id,
            us_aqi: first_idx.aqi,
            us_level: first_idx.level.clone(),
            us_category: first_idx.category.clone(),
            primary_pollutant: first_idx.primary_pollutant.as_ref().map(|p| p.name.clone()),
        }))
    } else {
        warn!("No air quality data found");
        Json(ApiResponse::<AirData>::from_error(
            "No air quality index data found".to_string(),
        ))
    }
}

/// Get weather handler
///
/// Returns real-time weather data (Grid Weather Now) for the specified location.
///
/// # Parameters
///
/// * `state` - Shared application state containing QWeatherClient
/// * `query` - Query parameters containing `location` (city name or ID)
///
/// # Returns
///
/// JSON `ApiResponse` with `WeatherNow` in the `data` field.
///
/// # Example
///
/// GET /weather?location=Beijing
/// GET /weather?location=101010100
pub async fn get_weather(
    State(state): State<Arc<AppState>>,
    Query(query): Query<AirQuery>,
) -> Json<ApiResponse<WeatherNow>> {
    debug!("Received weather request: location={}", query.location);

    // 1. Get location information (coordinates)
    let location_info = match state.resolve_location(&query.location).await {
        Ok(info) => info,
        Err(err) => return Json(err.cast_error()),
    };

    debug!(
        "Fetching weather data: location_id={}, lat={}, lon={}",
        location_info.location_id, location_info.lat, location_info.lon
    );

    // 2. Get real-time weather data
    match state.get_weather_data(&location_info).await {
        Ok(now) => {
            info!(
                "Weather data fetch successful: location_id={}, temp={:?}",
                location_info.location_id, now.temp
            );
            Json(ApiResponse::success(now))
        }
        Err(err) => Json(err.cast_error()),
    }
}

/// Get sports suitability handler
///
/// Returns an evaluation of whether current weather and air quality conditions
/// are suitable for outdoor sports (cycling, running).
///
/// # Parameters
///
/// * `state` - Shared application state containing QWeatherClient
/// * `query` - Query parameters containing `location` (city name or ID)
///
/// # Returns
///
/// JSON `ApiResponse` with `Vec<SuitabilityResult>` in the `data` field.
///
/// # Example
///
/// GET /sports?location=Beijing
/// GET /sports?location=101010100
pub async fn get_sports_suitability(
    State(state): State<Arc<AppState>>,
    Query(query): Query<AirQuery>,
) -> Json<ApiResponse<Vec<SuitabilityResult>>> {
    debug!(
        "Received sports suitability request: location={}",
        query.location
    );

    // 1. Get location information (coordinates)
    let location_info = match state.resolve_location(&query.location).await {
        Ok(info) => info,
        Err(err) => return Json(err.cast_error()),
    };

    debug!(
        "Fetching sports suitability data: location_id={}, lat={}, lon={}",
        location_info.location_id, location_info.lat, location_info.lon
    );

    // 2. Concurrently fetch real-time weather and air quality data
    let (weather_result, air_result) = match tokio::try_join!(
        state.get_weather_data(&location_info),
        state.get_air_quality_data(&location_info)
    ) {
        Ok((weather, air)) => (weather, air),
        Err(err) => return Json(err.cast_error()),
    };

    // 3. Evaluate sports suitability
    let suitability_results = assess_sport_suitability(&weather_result, &air_result);

    info!(
        "Sports suitability evaluation complete: location_id={}, results={:?}",
        location_info.location_id, suitability_results
    );

    Json(ApiResponse::success(suitability_results))
}
