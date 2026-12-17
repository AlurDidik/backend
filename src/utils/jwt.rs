use jsonwebtoken::{DecodingKey, EncodingKey, Header, Validation, decode, encode};
use serde::{Deserialize, Serialize};
use sqlx::types::chrono::Utc;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct JwtClaims {
    pub sub: i64,
    pub username: String,
    pub full_name: String,
    pub roles: Vec<String>,
    #[serde(default)]
    pub permissions: Vec<String>,
    pub sid: String,
    pub iat: usize,
    pub exp: usize,
}

pub fn jwt_secret() -> String {
    std::env::var("JWT_SECRET")
        .ok()
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| "alurdidik-dev-secret-change-in-production".to_string())
}

pub fn jwt_access_expires_secs() -> i64 {
    std::env::var("JWT_ACCESS_EXPIRES_SECS")
        .ok()
        .and_then(|v| v.parse::<i64>().ok())
        .filter(|&v| v > 0)
        .unwrap_or(900)
}

pub fn issue_access_token(
    user_id: i64,
    username: &str,
    full_name: &str,
    role_codes: &[String],
    permission_codes: &[String],
    session_id: Uuid,
) -> Result<(String, i64), String> {
    let ttl = jwt_access_expires_secs();
    let now = Utc::now().timestamp() as usize;
    let claims = JwtClaims {
        sub: user_id,
        username: username.to_string(),
        full_name: full_name.to_string(),
        roles: role_codes.to_vec(),
        permissions: permission_codes.to_vec(),
        sid: session_id.to_string(),
        iat: now,
        exp: now + ttl as usize,
    };

    let token = encode(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret(jwt_secret().as_bytes()),
    )
    .map_err(|e| format!("Failed to sign JWT: {}", e))?;

    Ok((token, ttl))
}

pub fn verify_access_token(token: &str) -> Result<JwtClaims, String> {
    let mut validation = Validation::default();
    validation.validate_exp = true;
    decode::<JwtClaims>(
        token,
        &DecodingKey::from_secret(jwt_secret().as_bytes()),
        &validation,
    )
    .map(|data| data.claims)
    .map_err(|e| format!("Invalid or expired JWT: {}", e))
}
