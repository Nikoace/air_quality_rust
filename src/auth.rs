use crate::error::AppError;
use chrono::Utc;
use jsonwebtoken::{encode, Algorithm, EncodingKey, Header};
use tracing::debug;
use crate::models::Claims;

pub struct AuthManager {
    public_id: String,
    key_id: String,
    private_key: String,
}

impl AuthManager {
    pub fn new(public_id: String, key_id: String, private_key: String) -> Self {
        Self {
            public_id,
            key_id,
            private_key,
        }
    }

    /// 生成用于身份验证的 JWT 令牌
    pub fn generate_jwt(&self) -> Result<String, AppError> {
        let iat = Utc::now().timestamp() - 30; // 建议 iat 设置为当前时间之前的 30 秒
        let exp = iat + 3600;

        let claims = Claims {
            sub: self.public_id.clone(),
            iat,
            exp,
        };

        let mut header = Header::new(Algorithm::EdDSA);
        header.kid = Some(self.key_id.clone());
        header.typ = None; // 建议移除 typ 等保留字段
        
        let key_bytes = if self.private_key.contains("BEGIN PRIVATE KEY") {
            self.private_key.as_bytes().to_vec()
        } else {
            std::fs::read(&self.private_key)
                .map_err(AppError::IoError)?
        };

        let encoding_key = EncodingKey::from_ed_pem(&key_bytes)
            .map_err(|e| AppError::KeyError(format!("无法从 Ed25519 PEM 创建编码密钥: {}", e)))?;

        let token = encode(&header, &claims, &encoding_key)
            .map_err(AppError::JwtError)?;
        debug!("成功生成 JWT 令牌");

        Ok(token)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_generate_jwt() {
        // 使用一个伪造的 Ed25519 私钥 (PEM 格式) 进行测试
        // 这只是为了验证生成过程是否报错以及结构是否正确
        let private_key = "-----BEGIN PRIVATE KEY-----\nMC4CAQAwBQYDK2VwBCIEIBy7mK7X6+S0JvX/R3G7A5rT8yS7f/W8mXyTqXw/1v7R\n-----END PRIVATE KEY-----";
        let manager = AuthManager::new(
            "test_pub_id".to_string(),
            "test_key_id".to_string(),
            private_key.to_string(),
        );

        let token = manager.generate_jwt().expect("应该成功生成 JWT");
        println!("\nGenerated JWT Token for testing:\n{}\n", token);
        
        // 验证 token 是否包含三个部分
        let parts: Vec<&str> = token.split('.').collect();
        assert_eq!(parts.len(), 3);
    }
}
