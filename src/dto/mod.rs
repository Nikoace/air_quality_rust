//! Data Transfer Objects for external API responses
//!
//! This module contains structures for deserializing responses from external APIs
//! like QWeather. These are separate from domain models to maintain clean boundaries.

pub mod air;
pub mod geo;
pub mod weather;

pub use air::*;
pub use geo::*;
pub use weather::*;
