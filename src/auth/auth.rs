//! JWT authentication manager
//!
//! This module handles JWT token generation for QWeather API authentication.

use crate::error::AppError;
use chrono::Utc;
use jsonwebtoken::{encode, Algorithm, EncodingKey, Header};
use serde::{Deserialize, Serialize};
use tracing::debug;

/// JWT Claims structure
#[derive(Debug, Serialize, Deserialize)]
pub struct Claims {
    /// Project Public ID
    pub sub: String,
    /// Issue time (Unix timestamp)
    pub iat: i64,
    /// Expiration time (Unix timestamp)
    pub exp: i64,
}

/// JWT authentication manager
pub struct AuthManager {
    public_id: String,
    key_id: String,
    private_key: String,
}

impl AuthManager {
    /// Create a new authentication manager
    pub fn new(public_id: String, key_id: String, private_key: String) -> Self {
        Self {
            public_id,
            key_id,
            private_key,
        }
    }

    /// Generate JWT token for authentication
    pub fn generate_jwt(&self) -> Result<String, AppError> {
        // Recommended: set iat to 30 seconds before current time
        let iat = Utc::now().timestamp() - 30;
        let exp = iat + 3600;

        let claims = Claims {
            sub: self.public_id.clone(),
            iat,
            exp,
        };

        let mut header = Header::new(Algorithm::EdDSA);
        header.kid = Some(self.key_id.clone());
        // Recommended: remove reserved fields like typ
        header.typ = None;

        let key_bytes = if self.private_key.contains("BEGIN PRIVATE KEY") {
            self.private_key.as_bytes().to_vec()
        } else {
            std::fs::read(&self.private_key).map_err(AppError::IoError)?
        };

        let encoding_key = EncodingKey::from_ed_pem(&key_bytes).map_err(|e| {
            AppError::KeyError(format!(
                "Failed to create encoding key from Ed25519 PEM: {}",
                e
            ))
        })?;

        let token = encode(&header, &claims, &encoding_key).map_err(AppError::JwtError)?;
        debug!("Successfully generated JWT token");

        Ok(token)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_generate_jwt() {
        // Use a fake Ed25519 private key (PEM format) for testing
        // This only verifies the generation process doesn't error and structure is correct
        let private_key = "-----BEGIN PRIVATE KEY-----\nMC4CAQAwBQYDK2VwBCIEIBy7mK7X6+S0JvX/R3G7A5rT8yS7f/W8mXyTqXw/1v7R\n-----END PRIVATE KEY-----";
        let manager = AuthManager::new(
            "test_pub_id".to_string(),
            "test_key_id".to_string(),
            private_key.to_string(),
        );

        let token = manager
            .generate_jwt()
            .expect("Should successfully generate JWT");
        println!("\nGenerated JWT Token for testing:\n{}\n", token);

        // Verify token has three parts
        let parts: Vec<&str> = token.split('.').collect();
        assert_eq!(parts.len(), 3);
    }
}
