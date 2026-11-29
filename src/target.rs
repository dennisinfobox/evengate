//! Repository-relative target path validation.

/// Reject an absolute target or one that escapes through `..`.
pub fn validate_target(target: &str) -> Result<(), String> {
    let normalized = target.trim().replace('\\', "/");
    if normalized.starts_with('/') || normalized.split('/').any(|segment| segment == "..") {
        Err("Invalid target path".to_string())
    } else {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_validate_target() {
        assert!(validate_target("/etc/passwd").is_err());
        assert!(validate_target("../escape").is_err());
        assert!(validate_target("src/../Cargo.toml").is_err());
        assert!(validate_target("src\\..\\Cargo.toml").is_err());
        assert!(validate_target("a..b").is_ok());
        assert!(validate_target("./src/spec.rs").is_ok());
        assert!(validate_target("src/gate.rs").is_ok());
        assert!(validate_target("docs/spec.md").is_ok());
    }
}
