use serde::{Deserialize, Serialize};

/// 格点实时天气响应
#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WeatherNowResponse {
    /// API 状态码
    pub code: String,
    /// 当前 API 的最近更新时间
    pub update_time: Option<String>,
    /// 当前数据的响应式页面，便于嵌入网站或应用
    pub fx_link: Option<String>,
    /// 实时天气数据
    pub now: Option<WeatherNow>,
    /// 数据来源和许可信息
    pub refer: Option<crate::models::Refer>,
}

/// 实时天气数据详情
#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WeatherNow {
    /// 数据观测时间
    pub obs_time: Option<String>,
    /// 温度，默认单位：摄氏度
    pub temp: Option<String>,
    /// 天气状况的图标代码
    pub icon: Option<String>,
    /// 天气状况的文字描述，包括阴晴雨雪等天气状态的描述
    pub text: Option<String>,
    /// 风向360角度
    pub wind360: Option<String>,
    /// 风向
    pub wind_dir: Option<String>,
    /// 风力等级
    pub wind_scale: Option<String>,
    /// 风速，公里/小时
    pub wind_speed: Option<String>,
    /// 相对湿度，百分比数值
    pub humidity: Option<String>,
    /// 过去1小时降水量，默认单位：毫米
    pub precip: Option<String>,
    /// 大气压强，默认单位：百帕
    pub pressure: Option<String>,
    /// 云量，百分比数值
    pub cloud: Option<String>,
    /// 露点温度
    pub dew: Option<String>,
}
