use serde::{Deserialize, Serialize};

/// Sport type
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub enum Sport {
    Cycling,
    Running,
}

impl Sport {
    /// Get the display name for the sport
    pub fn name(&self) -> &'static str {
        match self {
            Sport::Cycling => "Cycling",
            Sport::Running => "Running",
        }
    }

    /// Get all available sports
    pub fn all() -> Vec<Sport> {
        vec![Sport::Cycling, Sport::Running]
    }
}

/// Sports suitability evaluation result
#[derive(Debug, Serialize, Deserialize)]
pub struct SuitabilityResult {
    pub sport: String,
    pub suitable: bool,
    pub reasons: Vec<String>,
}
