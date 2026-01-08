use crate::clients::qweather::QWeatherClient;
use crate::models::WeatherNow;
use axum::{
    extract::{Query, State},
    Json,
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tracing::{debug, error, info, warn};

/// API 服务状态
pub struct AppState {
    pub client: QWeatherClient,
}

/// 查询参数
#[derive(Deserialize)]
pub struct AirQuery {
    pub location: String,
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
}

/// 获取空气质量的处理器
pub async fn get_air_quality(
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
                        info!(
                            "城市搜索成功: query={}, matched={} ({})",
                            query.location, first.name, first.id
                        );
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

    debug!(
        "正在获取天气数据: location_id={}, lat={}, lon={}",
        final_location_id, lat, lon
    );

    // 2. 获取实时空气质量 (使用经纬度)
    match state.client.get_air_now(&lat, &lon).await {
        Ok(air_res) => {
            // 查找 US EPA 标准的数据
            let us_index = air_res
                .indexes
                .as_ref()
                .and_then(|indexes| indexes.iter().find(|i| i.code == "us-epa"));

            if let Some(idx) = us_index {
                info!(
                    "空气质量数据获取成功: location_id={}, us_aqi={:?}",
                    final_location_id, idx.aqi
                );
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
                    info!(
                        "未找到 US EPA 数据，使用默认数据: {}, aqi={:?}",
                        first_idx.name, first_idx.aqi
                    );
                    Json(ApiResponse {
                        success: true,
                        data: Some(AirData {
                            location_id: final_location_id,
                            us_aqi: first_idx.aqi,
                            us_level: first_idx.level.clone(),
                            us_category: first_idx.category.clone(),
                            primary_pollutant: first_idx
                                .primary_pollutant
                                .as_ref()
                                .map(|p| p.name.clone()),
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
        }
    }
}

/// 获取实时天气的处理器
///
/// 该接口用于获取指定位置的实时天气数据（Grid Weather Now）。
///
/// # 参数
///
/// * `state` - 共享的应用状态，包含 QWeatherClient 实例
/// * `query` - 查询参数，包含 `location` (城市名称或 ID)
///
/// # 返回值
///
/// 返回 JSON 格式的 `ApiResponse`，其中 `data` 字段包含 `WeatherNow` 结构体。
///
/// # 示例
///
/// GET /weather?location=Beijing
/// GET /weather?location=101010100
pub async fn get_weather(
    State(state): State<Arc<AppState>>,
    Query(query): Query<AirQuery>,
) -> Json<ApiResponse<WeatherNow>> {
    debug!("收到天气请求: location={}", query.location);

    // 1. 获取位置信息（经纬度），复用 lookup 逻辑
    // TODO: Extract this location lookup logic into a shared helper method on AppState or State
    let (lat, lon, final_location_id) = if query.location.chars().all(|c| c.is_ascii_digit()) {
        // ID lookup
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
                })
            }
        }
    } else {
        // Name lookup
        match state.client.lookup_location(&query.location).await {
            Ok(loc_res) if loc_res.code == "200" => {
                if let Some(locations) = loc_res.location {
                    if let Some(first) = locations.first() {
                        info!(
                            "城市搜索成功: query={}, matched={} ({})",
                            query.location, first.name, first.id
                        );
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
                })
            }
        }
    };

    debug!(
        "正在获取天气数据: location_id={}, lat={}, lon={}",
        final_location_id, lat, lon
    );

    // 2. 获取 Grid Weather Now (需要 lon,lat)
    // Client method needs "location" string, typically "lon,lat" for grid service
    let grid_location = format!("{},{}", lon, lat);

    match state.client.get_weather_now(&grid_location).await {
        Ok(res) if res.code == "200" => {
            if let Some(now) = res.now {
                info!(
                    "天气数据获取成功: location_id={}, temp={:?}",
                    final_location_id, now.temp
                );
                Json(ApiResponse {
                    success: true,
                    data: Some(now),
                    error: None,
                })
            } else {
                warn!("未找到天气数据内容");
                Json(ApiResponse {
                    success: true,
                    data: None,
                    error: Some("未找到天气数据".to_string()),
                })
            }
        }
        Ok(res) => {
            error!("API 返回错误代码: {}", res.code);
            Json(ApiResponse {
                success: false,
                data: None,
                error: Some(format!("API 错误: {}", res.code)),
            })
        }
        Err(e) => {
            error!("请求失败: error={}, location_id={}", e, final_location_id);
            Json(ApiResponse {
                success: false,
                data: None,
                error: Some(format!("请求失败: {}", e)),
            })
        }
    }
}

/// 获取运动适宜性的处理器
///
/// 该接口用于判断当前天气和空气质量是否适合户外运动（骑自行车、跑步）。
///
/// # 参数
///
/// * `state` - 共享的应用状态，包含 QWeatherClient 实例
/// * `query` - 查询参数，包含 `location` (城市名称或 ID)
///
/// # 返回值
///
/// 返回 JSON 格式的 `ApiResponse`，其中 `data` 字段包含 `Vec<SuitabilityResult>`。
///
/// # 示例
///
/// GET /sports?location=Beijing
/// GET /sports?location=101010100
pub async fn get_sports_suitability(
    State(state): State<Arc<AppState>>,
    Query(query): Query<AirQuery>,
) -> Json<ApiResponse<Vec<crate::models::SuitabilityResult>>> {
    debug!("收到运动适宜性请求: location={}", query.location);

    // 1. 获取位置信息（经纬度）
    let (lat, lon, final_location_id) = if query.location.chars().all(|c| c.is_ascii_digit()) {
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
                })
            }
        }
    } else {
        match state.client.lookup_location(&query.location).await {
            Ok(loc_res) if loc_res.code == "200" => {
                if let Some(locations) = loc_res.location {
                    if let Some(first) = locations.first() {
                        info!(
                            "城市搜索成功: query={}, matched={} ({})",
                            query.location, first.name, first.id
                        );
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
                })
            }
        }
    };

    debug!(
        "正在获取运动适宜性数据: location_id={}, lat={}, lon={}",
        final_location_id, lat, lon
    );

    // 2. 获取实时天气
    let grid_location = format!("{},{}", lon, lat);
    let weather_now = match state.client.get_weather_now(&grid_location).await {
        Ok(res) if res.code == "200" => {
            if let Some(now) = res.now {
                now
            } else {
                return Json(ApiResponse {
                    success: false,
                    data: None,
                    error: Some("未找到天气数据".to_string()),
                });
            }
        }
        Ok(res) => {
            return Json(ApiResponse {
                success: false,
                data: None,
                error: Some(format!("天气 API 错误: {}", res.code)),
            });
        }
        Err(e) => {
            error!("天气请求失败: error={}", e);
            return Json(ApiResponse {
                success: false,
                data: None,
                error: Some(format!("天气请求失败: {}", e)),
            });
        }
    };

    // 3. 获取实时空气质量
    let air_quality = match state.client.get_air_now(&lat, &lon).await {
        Ok(air_res) => {
            info!(
                "空气质量获取成功: location_id={}, air_res={:?}",
                final_location_id, air_res
            );
            air_res
        }
        Err(e) => {
            error!("空气质量请求失败: error={}", e);
            return Json(ApiResponse {
                success: false,
                data: None,
                error: Some(format!("空气质量请求失败: {}", e)),
            });
        }
    };

    // 4. 评估运动适宜性
    let suitability_results = crate::models::assess_sport_suitability(&weather_now, &air_quality);

    info!(
        "运动适宜性评估完成: location_id={}, results={:?}",
        final_location_id, suitability_results
    );

    Json(ApiResponse {
        success: true,
        data: Some(suitability_results),
        error: None,
    })
}
