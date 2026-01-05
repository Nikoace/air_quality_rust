use serde::{Deserialize, Serialize};

/// JWT 载荷（Claims）结构体
#[derive(Debug, Serialize, Deserialize)]
pub struct Claims {
    /// 项目公开 ID (Public ID)
    pub sub: String,
    /// 签发时间 (Unix 时间戳)
    pub iat: i64,
    /// 过期时间 (Unix 时间戳)
    pub exp: i64,
}
