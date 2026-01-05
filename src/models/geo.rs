use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct Refer {
    pub sources: Vec<String>,
    pub license: Vec<String>,
}

/// GeoAPI 城市搜索响应结构体
#[derive(Debug, Serialize, Deserialize)]
pub struct LocationResponse {
    /// API 状态码
    pub code: String,
    /// 搜索到的城市列表
    pub location: Option<Vec<Location>>,
    /// 数据来源信息
    pub refer: Option<Refer>,
}

/// 城市信息详情
#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Location {
    /// 城市名称
    pub name: String,
    /// 城市 ID
    pub id: String,
    /// 纬度
    pub lat: String,
    /// 经度
    pub lon: String,
    /// 该城市上级行政单位
    pub adm2: String,
    /// 该城市所属一级行政区域
    pub adm1: String,
    /// 该城市所属国家
    pub country: String,
    /// 时区
    pub tz: String,
    /// 时差
    pub utc_offset: String,
    /// 是否是核心城市
    pub is_dst: String,
    /// 城市类型
    #[serde(rename = "type")]
    pub type_field: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 测试城市搜索响应的解析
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
