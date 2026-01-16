//! Sports suitability evaluation service
//!
//! This module contains the business logic for evaluating whether current
//! weather and air quality conditions are suitable for outdoor sports.

use crate::domain::{Sport, SuitabilityResult};
use crate::dto::{AirQualityResponse, WeatherNow};

/// Evaluate sports suitability based on weather and air quality data
pub fn assess_sport_suitability(
    weather: &WeatherNow,
    air: &AirQualityResponse,
) -> Vec<SuitabilityResult> {
    Sport::all()
        .into_iter()
        .map(|sport| assess_single_sport(sport, weather, air))
        .collect()
}

fn assess_single_sport(
    sport: Sport,
    weather: &WeatherNow,
    air: &AirQualityResponse,
) -> SuitabilityResult {
    let mut suitable = true;
    let mut reasons = Vec::new();

    // Parse temperature
    let temp = parse_float(&weather.temp);
    // Parse wind speed (km/h)
    let wind_speed = parse_float(&weather.wind_speed);
    // Parse precipitation
    let precip = parse_float(&weather.precip);

    // Get AQI (using US EPA standard)
    let aqi = get_aqi(air);

    // Check AQI
    if let Some(aqi_value) = aqi {
        if aqi_value > 100.0 {
            suitable = false;
            reasons.push(format!(
                "Air quality index too high (AQI: {:.0})",
                aqi_value
            ));
        }
    } else {
        suitable = false;
        reasons.push("Unable to retrieve air quality data".to_string());
    }

    // Check precipitation
    if let Some(precip_value) = precip {
        if precip_value > 0.0 {
            suitable = false;
            reasons.push("Precipitation detected".to_string());
        }
    }

    // Check temperature and wind speed based on sport type
    match sport {
        Sport::Cycling => {
            // Ideal cycling temperature: 10°C - 27°C
            if let Some(temp_value) = temp {
                if temp_value < 10.0 {
                    suitable = false;
                    reasons.push(format!(
                        "Temperature too low ({:.1}°C, recommended ≥10°C)",
                        temp_value
                    ));
                } else if temp_value > 27.0 {
                    suitable = false;
                    reasons.push(format!(
                        "Temperature too high ({:.1}°C, recommended ≤27°C)",
                        temp_value
                    ));
                }
            }

            // Ideal cycling wind speed: <= 32 km/h
            if let Some(wind) = wind_speed {
                if wind > 32.0 {
                    suitable = false;
                    reasons.push(format!(
                        "Wind speed too high ({:.1} km/h, recommended ≤32 km/h)",
                        wind
                    ));
                }
            }
        }
        Sport::Running => {
            // Ideal running temperature: 5°C - 15°C
            if let Some(temp_value) = temp {
                if temp_value < 5.0 {
                    suitable = false;
                    reasons.push(format!(
                        "Temperature too low ({:.1}°C, recommended ≥5°C)",
                        temp_value
                    ));
                } else if temp_value > 15.0 {
                    suitable = false;
                    reasons.push(format!(
                        "Temperature too high ({:.1}°C, recommended ≤15°C)",
                        temp_value
                    ));
                }
            }

            // Ideal running wind speed: <= 24 km/h
            if let Some(wind) = wind_speed {
                if wind > 24.0 {
                    suitable = false;
                    reasons.push(format!(
                        "Wind speed too high ({:.1} km/h, recommended ≤24 km/h)",
                        wind
                    ));
                }
            }
        }
    }

    if suitable {
        reasons.push("Weather conditions are ideal for exercise".to_string());
    }

    SuitabilityResult {
        sport: sport.name().to_string(),
        suitable,
        reasons,
    }
}

/// Parse float from Option<String>
fn parse_float(opt: &Option<String>) -> Option<f32> {
    opt.as_ref()?.parse::<f32>().ok()
}

/// Get AQI from air quality response (preferring US EPA)
fn get_aqi(air: &AirQualityResponse) -> Option<f32> {
    air.indexes
        .as_ref()?
        .iter()
        .find(|idx| idx.code == "us-epa")
        .and_then(|idx| idx.aqi)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dto::{Index, Metadata};

    fn create_test_weather(temp: &str, wind_speed: &str, precip: &str) -> WeatherNow {
        WeatherNow {
            obs_time: Some("2026-01-07T16:00:00+09:00".to_string()),
            temp: Some(temp.to_string()),
            icon: None,
            text: Some("Clear".to_string()),
            wind360: None,
            wind_dir: Some("North".to_string()),
            wind_scale: None,
            wind_speed: Some(wind_speed.to_string()),
            humidity: None,
            precip: Some(precip.to_string()),
            pressure: None,
            cloud: None,
            dew: None,
        }
    }

    fn create_test_air(aqi: f32) -> AirQualityResponse {
        AirQualityResponse {
            metadata: Some(Metadata {
                tag: Some("test".to_string()),
            }),
            indexes: Some(vec![Index {
                code: "us-epa".to_string(),
                name: "AQI (US)".to_string(),
                aqi: Some(aqi),
                aqi_display: Some(aqi.to_string()),
                level: Some("1".to_string()),
                category: Some("Good".to_string()),
                color: None,
                primary_pollutant: None,
                health: None,
            }]),
            pollutants: None,
            stations: None,
        }
    }

    #[test]
    fn test_cycling_ideal_conditions() {
        let weather = create_test_weather("20", "15", "0");
        let air = create_test_air(50.0);
        let results = assess_sport_suitability(&weather, &air);

        let cycling = results.iter().find(|r| r.sport == "Cycling").unwrap();
        assert!(cycling.suitable, "Should be suitable for cycling");
    }

    #[test]
    fn test_cycling_too_cold() {
        let weather = create_test_weather("5", "15", "0");
        let air = create_test_air(50.0);
        let results = assess_sport_suitability(&weather, &air);

        let cycling = results.iter().find(|r| r.sport == "Cycling").unwrap();
        assert!(!cycling.suitable, "Too cold for cycling");
        assert!(cycling
            .reasons
            .iter()
            .any(|r| r.contains("Temperature too low")));
    }

    #[test]
    fn test_running_ideal_conditions() {
        let weather = create_test_weather("10", "10", "0");
        let air = create_test_air(50.0);
        let results = assess_sport_suitability(&weather, &air);

        let running = results.iter().find(|r| r.sport == "Running").unwrap();
        assert!(running.suitable, "Should be suitable for running");
    }

    #[test]
    fn test_poor_air_quality() {
        let weather = create_test_weather("15", "10", "0");
        let air = create_test_air(150.0);
        let results = assess_sport_suitability(&weather, &air);

        for result in results {
            assert!(
                !result.suitable,
                "Poor air quality is not suitable for exercise"
            );
            assert!(result.reasons.iter().any(|r| r.contains("Air quality")));
        }
    }

    #[test]
    fn test_rainy_weather() {
        let weather = create_test_weather("15", "10", "5.5");
        let air = create_test_air(50.0);
        let results = assess_sport_suitability(&weather, &air);

        for result in results {
            assert!(
                !result.suitable,
                "Rainy weather is not suitable for outdoor exercise"
            );
            assert!(result.reasons.iter().any(|r| r.contains("Precipitation")));
        }
    }
}
