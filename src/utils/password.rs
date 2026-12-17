use bcrypt::{hash, verify};

const MAX_BCRYPT_BYTES: usize = 72;

/// Read `BCRYPT_COST` from env (default `10`, clamped to `4..=14`).
pub fn bcrypt_cost() -> u32 {
    std::env::var("BCRYPT_COST")
        .ok()
        .and_then(|v| v.parse::<u32>().ok())
        .map(|c| c.clamp(4, 14))
        .unwrap_or(10)
}

/// Hash a plain password synchronously with bcrypt (enforcing the 72-byte bcrypt limit).
pub fn hash_password(plain: &str) -> Result<String, String> {
    if plain.len() > MAX_BCRYPT_BYTES {
        return Err(format!(
            "Password exceeds maximum bcrypt length of {MAX_BCRYPT_BYTES} bytes"
        ));
    }
    hash(plain, bcrypt_cost()).map_err(|e| format!("Failed to hash password: {e}"))
}

/// Verify a plain password synchronously against a bcrypt hash.
pub fn verify_password(plain: &str, hashed: &str) -> Result<bool, String> {
    if plain.len() > MAX_BCRYPT_BYTES {
        return Ok(false);
    }
    verify(plain, hashed).map_err(|e| format!("Password verification error: {e}"))
}

/// Hash a password on Tokio's blocking thread pool so async workers are never stalled.
pub async fn hash_password_async(plain: String) -> Result<String, String> {
    tokio::task::spawn_blocking(move || hash_password(&plain))
        .await
        .map_err(|e| format!("Password hashing task failed: {e}"))?
}

/// Verify a password on Tokio's blocking thread pool so async workers are never stalled.
pub async fn verify_password_async(plain: String, hashed: String) -> Result<bool, String> {
    tokio::task::spawn_blocking(move || verify_password(&plain, &hashed))
        .await
        .map_err(|e| format!("Password verification task failed: {e}"))?
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_passwords_exceeding_72_bytes() {
        let long_pw = "a".repeat(73);
        assert!(hash_password(&long_pw).is_err());
        assert!(!verify_password(&long_pw, "$2b$10$invalid").expect("ok false"));
    }
}
