//! PocketBase unique-index violation detection.
//!
//! One reason to change: how the adapter recognizes an already-existing row.

/// Whether a PocketBase error body reports a unique-index violation (the row
/// already exists, e.g. a concurrent run inserted the same match pair).
pub fn is_unique_violation(detail: &str) -> bool {
    detail.contains("validation_not_unique")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_unique_violation_body() {
        assert!(is_unique_violation(
            r#"{"data":{},"message":"Failed to create record: validation_not_unique"}"#
        ));
        assert!(!is_unique_violation("connection refused"));
    }
}
