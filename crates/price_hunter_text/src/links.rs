//! Link hygiene and PocketBase filter escaping.

/// True for links that don't point anywhere useful for a product page:
/// `#` anchors, `javascript:` stubs, `mailto:`/`tel:`, and bare fragment
/// links (e.g. `https://site/category#`). Those are usually icon/button
/// links that appear before the real product link in the card.
pub fn is_placeholder_href(href: &str) -> bool {
    let href = href.trim();
    if href.is_empty() || href == "#" {
        return true;
    }
    if ["javascript:", "mailto:", "tel:", "data:"]
        .iter()
        .any(|prefix| href.starts_with(prefix))
    {
        return true;
    }
    href.ends_with('#')
}

/// Escapes a value for use inside a PocketBase filter string literal. Single
/// quotes and backslashes must be backslash-escaped or the filter parses
/// wrong (e.g. `name='A Drop d'Issey...'` → HTTP 400), which used to
/// abort the whole save and silently drop the rest of a capture.
pub fn escape_filter(value: &str) -> String {
    value.replace('\\', "\\\\").replace('\'', "\\'")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn placeholders_detected() {
        assert!(is_placeholder_href("#"));
        assert!(is_placeholder_href("javascript:void(0)"));
        assert!(is_placeholder_href("https://site/category#"));
        assert!(!is_placeholder_href("/producto/axe-gold-150-ml"));
    }

    #[test]
    fn escape_filter_handles_apostrophes_and_backslashes() {
        assert_eq!(escape_filter("plain"), "plain");
        assert_eq!(escape_filter("A Drop d'Issey"), "A Drop d\\'Issey");
        assert_eq!(escape_filter(r"a\b"), r"a\\b");
        assert_eq!(escape_filter(r"back\'slash"), r"back\\\'slash");
    }
}
