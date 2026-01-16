use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct Refer {
    pub sources: Vec<String>,
    pub license: Vec<String>,
}

/// GeoAPI city search response structure
#[derive(Debug, Serialize, Deserialize)]
pub struct LocationResponse {
    /// API status code
    pub code: String,
    /// List of matching cities
    pub location: Option<Vec<Location>>,
    /// Data source information
    pub refer: Option<Refer>,
}

/// City information details
#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Location {
    /// City name
    pub name: String,
    /// City ID
    pub id: String,
    /// Latitude
    pub lat: String,
    /// Longitude
    pub lon: String,
    /// Parent administrative unit
    pub adm2: String,
    /// First-level administrative region
    pub adm1: String,
    /// Country
    pub country: String,
    /// Timezone
    pub tz: String,
    /// UTC offset
    pub utc_offset: String,
    /// Daylight saving time flag
    pub is_dst: String,
    /// Location type
    #[serde(rename = "type")]
    pub type_field: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_location() {
        let json = r#"{
            "code": "200",
            "location": [
                {
                    "name": "北京",
                    "id": "101010100",
                    "lat": "39.90498",
                    "lon": "116.40528",
                    "adm2": "北京",
                    "adm1": "北京市",
                    "country": "中国",
                    "tz": "Asia/Shanghai",
                    "utcOffset": "+08:00",
                    "isDst": "0",
                    "type": "city",
                    "rank": "10",
                    "fxLink": "http://hfx.link/2ax1"
                }
            ],
            "refer": {
                "sources": ["QWeather"],
                "license": ["no commercial use"]
            }
        }"#;

        let response: LocationResponse = serde_json::from_str(json).unwrap();
        assert_eq!(response.code, "200");
        let locations = response.location.unwrap();
        assert_eq!(locations[0].name, "北京");
        assert_eq!(locations[0].id, "101010100");
    }
}
