//! Application error types
//!
//! This module defines custom error types for the application.

use thiserror::Error;

/// Application error type
#[derive(Error, Debug)]
pub enum AppError {
    #[error("Authentication error: {0}")]
    AuthError(String),

    #[error("Network error: {0}")]
    NetworkError(#[from] reqwest::Error),

    #[error("JSON parsing error: {0}")]
    JsonError(#[from] serde_json::Error),

    #[error("IO error: {0}")]
    IoError(#[from] std::io::Error),

    #[error("Configuration error: {0}")]
    ConfigError(#[from] config::ConfigError),

    #[error("Header error: {0}")]
    HeaderError(#[from] reqwest::header::InvalidHeaderValue),

    #[error("Key error: {0}")]
    KeyError(String),

    #[error("JWT error: {0}")]
    JwtError(#[from] jsonwebtoken::errors::Error),

    #[error("API request failed with status {0}: {1}")]
    ApiRequestFailed(reqwest::StatusCode, String),

    #[error("Unknown error: {0}")]
    Unknown(String),
}
