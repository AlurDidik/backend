use bcrypt::{hash, verify};

pub fn hash_password(plain: &str) -> Result<String, String> {
    hash(plain, 10).map_err(|e| format!("Failed to hash password: {}", e))
}

pub fn verify_password(plain: &str, hashed: &str) -> Result<bool, String> {
    verify(plain, hashed).map_err(|e| format!("Password verification error: {}", e))
}
