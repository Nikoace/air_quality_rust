use axum::{
    extract::{Query, State},
    routing::get,
    Json, Router,
};
use tracing::{info, error, debug, warn};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use crate::client::QWeatherClient;

/// API 服务状态
struct AppState {
    client: QWeatherClient,
}

/// 查询参数
#[derive(Deserialize)]
pub struct AirQuery {
    location: String,
}

/// 统一的 API 响应结构
#[derive(Serialize)]
pub struct ApiResponse<T> {
    pub success: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<T>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

/// 空气质量数据响应体
#[derive(Serialize)]
pub struct AirData {
    pub location_id: String,
    pub us_aqi: Option<f32>,
    pub us_level: Option<String>,
    pub us_category: Option<String>,
    pub primary_pollutant: Option<String>,
    // 可以根据需要添加更多字段
}

/// 启动 API 服务器
pub async fn run_server(public_id: String, key_id: String, private_key: String, api_host: String, geo_host: String, port: u16) -> anyhow::Result<()> {
    let client = QWeatherClient::new(public_id, key_id, private_key, api_host, geo_host);
    let state = Arc::new(AppState { client });

    let app = Router::new()
        .route("/air", get(get_air_quality))
        .layer(tower_http::trace::TraceLayer::new_for_http())
        .with_state(state);

    let listener = tokio::net::TcpListener::bind(format!("0.0.0.0:{}", port)).await?;
    info!("API 服务器已启动，监听端口: {}", port);
    info!("访问示例: http://localhost:{}/air?location=北京", port);
    
    axum::serve(listener, app).await?;
    Ok(())
}

/// 获取空气质量的处理器
async fn get_air_quality(
    State(state): State<Arc<AppState>>,
    Query(query): Query<AirQuery>,
) -> Json<ApiResponse<AirData>> {
    debug!("收到请求: location={}", query.location);
    
    // 1. 获取位置信息（经纬度）
    let (lat, lon, final_location_id) = if query.location.chars().all(|c| c.is_ascii_digit()) {
        // 如果是数字 ID，先查找经纬度
        match state.client.lookup_location(&query.location).await {
            Ok(loc_res) if loc_res.code == "200" => {
                if let Some(locations) = loc_res.location {
                    if let Some(first) = locations.first() {
                        (first.lat.clone(), first.lon.clone(), first.id.clone())
                    } else {
                         return Json(ApiResponse {
                            success: false,
                            data: None,
                            error: Some("未找到匹配的城市 ID".to_string()),
                        });
                    }
                } else {
                     return Json(ApiResponse {
                        success: false,
                        data: None,
                        error: Some("未找到匹配的城市 ID".to_string()),
                    });
                }
            }
            _ => {
                 return Json(ApiResponse {
                    success: false,
                    data: None,
                    error: Some("城市 ID 搜索失败".to_string()),
                });
            }
        }
    } else {
        // 如果是名称，查找经纬度
        match state.client.lookup_location(&query.location).await {
            Ok(loc_res) if loc_res.code == "200" => {
                if let Some(locations) = loc_res.location {
                    if let Some(first) = locations.first() {
                        info!("城市搜索成功: query={}, matched={} ({})", query.location, first.name, first.id);
                        (first.lat.clone(), first.lon.clone(), first.id.clone())
                    } else {
                        return Json(ApiResponse {
                            success: false,
                            data: None,
                            error: Some("未找到匹配的城市".to_string()),
                        });
                    }
                } else {
                    return Json(ApiResponse {
                        success: false,
                        data: None,
                        error: Some("未找到匹配的城市".to_string()),
                    });
                }
            }
            _ => {
                return Json(ApiResponse {
                    success: false,
                    data: None,
                    error: Some("城市搜索失败".to_string()),
                });
            }
        }
    };

    debug!("正在获取天气数据: location_id={}, lat={}, lon={}", final_location_id, lat, lon);
    
    // 2. 获取实时空气质量 (使用经纬度)
    match state.client.get_air_now(&lat, &lon).await {
        Ok(air_res) => {
            // 查找 US EPA 标准的数据
            let us_index = air_res.indexes.as_ref().and_then(|indexes| {
                indexes.iter().find(|i| i.code == "us-epa")
            });

            if let Some(idx) = us_index {
                info!("空气质量数据获取成功: location_id={}, us_aqi={:?}", final_location_id, idx.aqi);
                Json(ApiResponse {
                    success: true,
                    data: Some(AirData {
                        location_id: final_location_id,
                        us_aqi: idx.aqi,
                        us_level: idx.level.clone(),
                        us_category: idx.category.clone(),
                        primary_pollutant: idx.primary_pollutant.as_ref().map(|p| p.name.clone()),
                    }),
                    error: None,
                })
            } else {
                // 如果没有 us-epa，尝试找第一个
                if let Some(first_idx) = air_res.indexes.as_ref().and_then(|i| i.first()) {
                     info!("未找到 US EPA 数据，使用默认数据: {}, aqi={:?}", first_idx.name, first_idx.aqi);
                     Json(ApiResponse {
                        success: true,
                        data: Some(AirData {
                            location_id: final_location_id,
                            us_aqi: first_idx.aqi,
                            us_level: first_idx.level.clone(),
                            us_category: first_idx.category.clone(),
                             primary_pollutant: first_idx.primary_pollutant.as_ref().map(|p| p.name.clone()),
                        }),
                        error: None,
                    })
                } else {
                    warn!("未找到任何空气质量数据");
                     Json(ApiResponse {
                        success: true, 
                        data: None,
                        error: Some("未找到空气质量指数数据".to_string()),
                    })
                }
            }
        }
        Err(e) => {
            error!("请求失败: error={}, location_id={}", e, final_location_id);
            Json(ApiResponse {
                success: false,
                data: None,
                error: Some(format!("请求失败: {}", e)),
            })
        },
    }
}
