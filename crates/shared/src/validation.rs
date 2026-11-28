use serde::{Deserialize, Serialize};

pub const MIN_FULL_NAME_LEN: usize = 2;
pub const MAX_FULL_NAME_LEN: usize = 80;

pub const VALID_SEMESTERS: [&str; 8] = ["S1", "S2", "S3", "S4", "S5", "S6", "S7", "S8"];

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ValidationIssue {
    pub field: String,
    pub message: String,
}

pub fn normalize_full_name(raw: &str) -> String {
    raw.split_whitespace().collect::<Vec<_>>().join(" ")
}

pub fn validate_full_name(raw: &str) -> Result<String, String> {
    let normalized = normalize_full_name(raw);
    let char_count = normalized.chars().count();
    if char_count < MIN_FULL_NAME_LEN {
        return Err(format!(
            "Full name must be at least {MIN_FULL_NAME_LEN} characters."
        ));
    }
    if char_count > MAX_FULL_NAME_LEN {
        return Err(format!(
            "Full name cannot exceed {MAX_FULL_NAME_LEN} characters."
        ));
    }
    if !normalized
        .chars()
        .all(|c| c.is_alphabetic() || matches!(c, ' ' | '.' | '\'' | '-'))
    {
        return Err(
            "Full name may only contain letters, spaces, periods, apostrophes, and hyphens."
                .to_string(),
        );
    }
    Ok(normalized)
}

pub fn normalize_indian_phone(raw: &str) -> String {
    raw.trim()
        .chars()
        .filter(|c| c.is_ascii_digit())
        .collect()
}

/// Validates a 10-digit Indian mobile number starting with digits 6-9.
pub fn validate_indian_phone(raw: &str) -> Result<String, String> {
    let trimmed = raw.trim();
    if !trimmed.chars().all(|c| c.is_ascii_digit()) {
        return Err("Phone number must contain exactly 10 digits with no spaces or symbols.".to_string());
    }
    if trimmed.len() != 10 {
        return Err("Phone number must be an exact 10-digit Indian mobile number.".to_string());
    }
    let first = trimmed.as_bytes()[0];
    if !matches!(first, b'6'..=b'9') {
        return Err("Indian mobile numbers must start with 6, 7, 8, or 9.".to_string());
    }
    Ok(trimmed.to_string())
}

pub fn validate_semester_code(raw: &str) -> Result<String, String> {
    let code = raw.trim().to_ascii_uppercase();
    if VALID_SEMESTERS.contains(&code.as_str()) {
        Ok(code)
    } else {
        Err("Semester must be one of S1 through S8.".to_string())
    }
}

/// Masks a 10-digit phone number so only the last 4 digits are visible.
pub fn mask_phone(phone: &str) -> String {
    let len = phone.chars().count();
    if len <= 4 {
        return "*".repeat(len);
    }
    let visible: String = phone.chars().skip(len - 4).collect();
    format!("{}{}", "*".repeat(len - 4), visible)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn valid_and_invalid_names() {
        assert_eq!(
            validate_full_name("  Aarav   Sharma  ").unwrap(),
            "Aarav Sharma"
        );
        assert!(validate_full_name("A").is_err());
        assert!(validate_full_name("User123").is_err());
        assert!(validate_full_name("M. K. Nair").is_ok());
    }

    #[test]
    fn valid_and_invalid_indian_phones() {
        assert_eq!(validate_indian_phone("9876543210").unwrap(), "9876543210");
        assert!(validate_indian_phone("5876543210").is_err());
        assert!(validate_indian_phone("987654321").is_err());
        assert!(validate_indian_phone("+919876543210").is_err());
        assert!(validate_indian_phone("98765 43210").is_err());
    }

    #[test]
    fn semester_validation_and_phone_masking() {
        assert_eq!(validate_semester_code("s3").unwrap(), "S3");
        assert!(validate_semester_code("S9").is_err());
        assert_eq!(mask_phone("9876543210"), "******3210");
    }
}
