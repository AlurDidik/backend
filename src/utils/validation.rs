use crate::error::AppError;
use crate::routes::ErrorDetail;

/// Validate password complexity and bcrypt 72-byte limit.
pub fn validate_password_strength(password: &str, field_name: &str) -> Result<(), AppError> {
    let mut issues = Vec::new();
    if password.len() < 8 {
        issues.push(crate::tr!("validation.password_min_length"));
    }
    if password.len() > 72 {
        issues.push(crate::tr!("validation.password_max_length"));
    }
    let has_letter = password.chars().any(|c| c.is_ascii_alphabetic());
    let has_digit = password.chars().any(|c| c.is_ascii_digit());
    if !has_letter || !has_digit {
        issues.push(crate::tr!("validation.password_letter_digit"));
    }

    if issues.is_empty() {
        return Ok(());
    }

    Err(AppError::validation_with_details(
        crate::tr!("validation.invalid_password"),
        issues
            .into_iter()
            .map(|issue| ErrorDetail {
                field: field_name.to_string(),
                issue: issue.to_string(),
            })
            .collect(),
    ))
}

/// Trim and normalize an identifier (username or email).
pub fn normalize_identifier(raw: &str) -> String {
    raw.trim().to_string()
}

/// Validate basic email format when provided.
pub fn validate_email(email: &str) -> Result<String, AppError> {
    let trimmed = email.trim().to_ascii_lowercase();
    let Some((local, domain)) = trimmed.split_once('@') else {
        return Err(AppError::bad_request("Invalid email format"));
    };
    if local.is_empty() || !domain.contains('.') || domain.starts_with('.') || domain.ends_with('.')
    {
        return Err(AppError::bad_request("Invalid email format"));
    }
    Ok(trimmed)
}

/// Validate username format (`3..=60` chars, alphanumeric / `_` / `.` / `-`).
pub fn validate_username(username: &str) -> Result<String, AppError> {
    let trimmed = username.trim();
    let valid = (3..=60).contains(&trimmed.len())
        && trimmed
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '.' | '-'));
    if !valid {
        return Err(AppError::bad_request(
            "Username must be 3-60 characters (letters, numbers, _, ., -)",
        ));
    }
    Ok(trimmed.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validation_helpers_accept_valid_and_reject_invalid() {
        assert!(validate_email("User@Example.COM").is_ok());
        assert!(validate_email("invalid-email").is_err());
        assert!(validate_username("admin_01").is_ok());
        assert!(validate_username("ab").is_err());
        assert!(validate_password_strength("StrongPass#1", "password").is_ok());
        assert!(validate_password_strength("weak", "password").is_err());
    }
}
