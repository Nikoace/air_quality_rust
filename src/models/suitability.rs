use crate::models::{AirQualityResponse, WeatherNow};
use serde::{Deserialize, Serialize};

/// 运动类型
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub enum Sport {
    Cycling,
    Running,
}

impl Sport {
    pub fn name(&self) -> &'static str {
        match self {
            Sport::Cycling => "骑自行车",
            Sport::Running => "跑步",
        }
    }
}

/// 运动适宜性结果
#[derive(Debug, Serialize, Deserialize)]
pub struct SuitabilityResult {
    pub sport: String,
    pub suitable: bool,
    pub reasons: Vec<String>,
}

/// 评估运动适宜性
pub fn assess_sport_suitability(
    weather: &WeatherNow,
    air: &AirQualityResponse,
) -> Vec<SuitabilityResult> {
    vec![
        assess_single_sport(Sport::Cycling, weather, air),
        assess_single_sport(Sport::Running, weather, air),
    ]
}

fn assess_single_sport(
    sport: Sport,
    weather: &WeatherNow,
    air: &AirQualityResponse,
) -> SuitabilityResult {
    let mut suitable = true;
    let mut reasons = Vec::new();

    // 解析温度
    let temp = parse_float(&weather.temp);
    // 解析风速 (km/h)
    let wind_speed = parse_float(&weather.wind_speed);
    // 解析降水量
    let precip = parse_float(&weather.precip);

    // 获取 AQI (使用 US EPA 标准)
    let aqi = get_aqi(air);

    // 检查 AQI
    if let Some(aqi_value) = aqi {
        if aqi_value > 100.0 {
            suitable = false;
            reasons.push(format!("空气质量指数过高 (AQI: {:.0})", aqi_value));
        }
    } else {
        suitable = false;
        reasons.push("无法获取空气质量数据".to_string());
    }

    // 检查降水
    if let Some(precip_value) = precip {
        if precip_value > 0.0 {
            suitable = false;
            reasons.push("有降水".to_string());
        }
    }

    // 根据运动类型检查温度和风速
    match sport {
        Sport::Cycling => {
            // 骑行理想温度: 10°C - 27°C
            if let Some(temp_value) = temp {
                if temp_value < 10.0 {
                    suitable = false;
                    reasons.push(format!("温度过低 ({:.1}°C, 建议 ≥10°C)", temp_value));
                } else if temp_value > 27.0 {
                    suitable = false;
                    reasons.push(format!("温度过高 ({:.1}°C, 建议 ≤27°C)", temp_value));
                }
            }

            // 骑行理想风速: <= 32 km/h
            if let Some(wind) = wind_speed {
                if wind > 32.0 {
                    suitable = false;
                    reasons.push(format!("风速过大 ({:.1} km/h, 建议 ≤32 km/h)", wind));
                }
            }
        }
        Sport::Running => {
            // 跑步理想温度: 5°C - 15°C
            if let Some(temp_value) = temp {
                if temp_value < 5.0 {
                    suitable = false;
                    reasons.push(format!("温度过低 ({:.1}°C, 建议 ≥5°C)", temp_value));
                } else if temp_value > 15.0 {
                    suitable = false;
                    reasons.push(format!("温度过高 ({:.1}°C, 建议 ≤15°C)", temp_value));
                }
            }

            // 跑步理想风速: <= 24 km/h
            if let Some(wind) = wind_speed {
                if wind > 24.0 {
                    suitable = false;
                    reasons.push(format!("风速过大 ({:.1} km/h, 建议 ≤24 km/h)", wind));
                }
            }
        }
    }

    if suitable {
        reasons.push("天气条件理想，适合运动".to_string());
    }

    SuitabilityResult {
        sport: sport.name().to_string(),
        suitable,
        reasons,
    }
}

/// 从 Option<String> 解析浮点数
fn parse_float(opt: &Option<String>) -> Option<f32> {
    opt.as_ref()?.parse::<f32>().ok()
}

/// 从空气质量响应中获取 AQI (优先使用 US EPA)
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
    use crate::models::{Index, Metadata};

    fn create_test_weather(temp: &str, wind_speed: &str, precip: &str) -> WeatherNow {
        WeatherNow {
            obs_time: Some("2026-01-07T16:00:00+09:00".to_string()),
            temp: Some(temp.to_string()),
            icon: None,
            text: Some("晴".to_string()),
            wind360: None,
            wind_dir: Some("北".to_string()),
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

        let cycling = results.iter().find(|r| r.sport == "骑自行车").unwrap();
        assert!(cycling.suitable, "应该适合骑行");
    }

    #[test]
    fn test_cycling_too_cold() {
        let weather = create_test_weather("5", "15", "0");
        let air = create_test_air(50.0);
        let results = assess_sport_suitability(&weather, &air);

        let cycling = results.iter().find(|r| r.sport == "骑自行车").unwrap();
        assert!(!cycling.suitable, "温度过低不适合骑行");
        assert!(cycling.reasons.iter().any(|r| r.contains("温度过低")));
    }

    #[test]
    fn test_running_ideal_conditions() {
        let weather = create_test_weather("10", "10", "0");
        let air = create_test_air(50.0);
        let results = assess_sport_suitability(&weather, &air);

        let running = results.iter().find(|r| r.sport == "跑步").unwrap();
        assert!(running.suitable, "应该适合跑步");
    }

    #[test]
    fn test_poor_air_quality() {
        let weather = create_test_weather("15", "10", "0");
        let air = create_test_air(150.0);
        let results = assess_sport_suitability(&weather, &air);

        for result in results {
            assert!(!result.suitable, "空气质量差不适合运动");
            assert!(result.reasons.iter().any(|r| r.contains("空气质量")));
        }
    }

    #[test]
    fn test_rainy_weather() {
        let weather = create_test_weather("15", "10", "5.5");
        let air = create_test_air(50.0);
        let results = assess_sport_suitability(&weather, &air);

        for result in results {
            assert!(!result.suitable, "下雨不适合户外运动");
            assert!(result.reasons.iter().any(|r| r.contains("降水")));
        }
    }
}
