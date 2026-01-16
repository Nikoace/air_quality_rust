//! Air Quality API
//!
//! A Rust-based API service that retrieves real-time air quality data
//! using the QWeather (HeFeng Weather) API.

pub mod api;
pub mod auth;
pub mod clients;
pub mod config;
pub mod domain;
pub mod dto;
pub mod error;
pub mod services;

// Re-exports for convenience
pub use api::server::run_server;
pub use clients::qweather::QWeatherClient;
pub use config::Settings;
pub use domain::SuitabilityResult;
pub use error::AppError;
pub use services::assess_sport_suitability;
