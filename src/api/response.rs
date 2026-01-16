use serde::Serialize;

/// Unified API response structure
#[derive(Serialize)]
pub struct ApiResponse<T> {
    pub success: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<T>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

impl<T> ApiResponse<T> {
    /// Cast error response to a different type
    pub fn cast_error<U>(self) -> ApiResponse<U> {
        ApiResponse {
            success: self.success,
            data: None,
            error: self.error,
        }
    }

    /// Create an error response from a message
    pub fn from_error<U>(message: String) -> ApiResponse<U> {
        ApiResponse {
            success: false,
            data: None,
            error: Some(message),
        }
    }

    /// Create a success response with data
    pub fn success(data: T) -> Self {
        Self {
            success: true,
            data: Some(data),
            error: None,
        }
    }
}

/// Air quality response payload
#[derive(Serialize)]
pub struct AirData {
    pub location_id: String,
    pub us_aqi: Option<f32>,
    pub us_level: Option<String>,
    pub us_category: Option<String>,
    pub primary_pollutant: Option<String>,
}
