//! PocketBase `""`-means-unset convention in one place.
//!
//! PocketBase serializes unset relations as `""`, not `null`. Every
//! use-case that reads `product_id`, `brand_id` or trims optional text
//! goes through here so the convention has a single reason to change.
//!
//! One reason to change: how "unset" relation ids are recognized.

/// Whether a relation id counts as set (`non-empty`).
pub fn is_set(id: &str) -> bool {
    !id.is_empty()
}

/// Returns the id when it is set, `None` when it is `None` or `""`.
pub fn as_set(id: Option<&str>) -> Option<&str> {
    id.filter(|s| !s.is_empty())
}

/// Returns the linked id of an optional record field (`&Option<String>`)
/// when it is set, `None` otherwise.
pub fn linked(opt: &Option<String>) -> Option<&str> {
    opt.as_deref().filter(|s| !s.is_empty())
}

/// Trims optional scraped text, returning `None` when missing or blank.
pub fn trimmed(opt: Option<&str>) -> Option<&str> {
    opt.map(str::trim).filter(|s| !s.is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_string_is_unset() {
        assert!(!is_set(""));
        assert!(is_set("rec123"));
    }

    #[test]
    fn as_set_drops_empty() {
        assert_eq!(as_set(Some("")), None);
        assert_eq!(as_set(Some("rec123")), Some("rec123"));
        assert_eq!(as_set(None), None);
    }

    #[test]
    fn linked_handles_option_string() {
        assert_eq!(linked(&None), None);
        assert_eq!(linked(&Some(String::new())), None);
        assert_eq!(linked(&Some("rec123".to_string())), Some("rec123"));
    }

    #[test]
    fn trimmed_drops_blank() {
        assert_eq!(trimmed(None), None);
        assert_eq!(trimmed(Some("  ")), None);
        assert_eq!(trimmed(Some(" Nike ")), Some("Nike"));
    }
}
