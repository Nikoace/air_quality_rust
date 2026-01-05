use serde::{Deserialize, Serialize};

/// 新版空气质量 API 响应
#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AirQualityResponse {
    pub metadata: Option<Metadata>,
    pub indexes: Option<Vec<Index>>,
    pub pollutants: Option<Vec<Pollutant>>,
    pub stations: Option<Vec<Station>>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Metadata {
    pub tag: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Index {
    pub code: String,
    pub name: String,
    pub aqi: Option<f32>,
    pub aqi_display: Option<String>,
    pub level: Option<String>,
    pub category: Option<String>,
    pub color: Option<Color>,
    pub primary_pollutant: Option<PrimaryPollutant>,
    pub health: Option<Health>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Color {
    pub red: u8,
    pub green: u8,
    pub blue: u8,
    pub alpha: f32,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PrimaryPollutant {
    pub code: String,
    pub name: String,
    pub full_name: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Health {
    pub effect: Option<String>,
    pub advice: Option<Advice>,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Advice {
    pub general_population: Option<String>,
    pub sensitive_population: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Pollutant {
    pub code: String,
    pub name: String,
    pub full_name: Option<String>,
    pub concentration: Option<Concentration>,
    pub sub_indexes: Option<Vec<SubIndex>>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Concentration {
    pub value: f32,
    pub unit: String,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SubIndex {
    pub code: String,
    pub aqi: Option<f32>,
    pub aqi_display: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Station {
    pub id: String,
    pub name: String,
}


// 简单的单元测试，用于验证 JSON 解析
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_new_air_quality_response() {
        let json = r#"{
            "metadata": { "tag": "test_tag" },
            "indexes": [
                {
                    "code": "us-epa",
                    "name": "AQI (US)",
                    "aqi": 46.0,
                    "aqiDisplay": "46",
                    "level": "1",
                    "category": "Good",
                    "color": { "red": 0, "green": 228, "blue": 0, "alpha": 1.0 },
                    "health": {
                        "effect": "No health effects.",
                        "advice": {
                            "generalPopulation": "Keep going.",
                            "sensitivePopulation": "Take care."
                        }
                    }
                }
            ],
            "pollutants": [
                {
                    "code": "pm2p5",
                    "name": "PM 2.5",
                    "concentration": { "value": 11.0, "unit": "μg/m3" }
                }
            ]
        }"#;

        let res: AirQualityResponse = serde_json::from_str(json).unwrap();
        assert!(res.indexes.is_some());
        let index = &res.indexes.unwrap()[0];
        assert_eq!(index.code, "us-epa");
        assert_eq!(index.aqi, Some(46.0));
        assert_eq!(index.category, Some("Good".to_string()));
    }
}
