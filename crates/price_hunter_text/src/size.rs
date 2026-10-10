//! Product-size detection: `N unit` substrings in names, SKU selectors,
//! and product URL slugs.

use super::collapse_whitespace;

/// Recognized product-size units, case-insensitive.
pub fn is_size_unit(unit: &str) -> bool {
    matches!(
        unit.to_ascii_lowercase().as_str(),
        "ml" | "g" | "gr" | "l" | "lt"
    )
}

/// Returns the first `N unit` substring in `text` (e.g. `100 ml`, `100ml`,
/// `100 Ml`, `X50ML`, `132 g`), preserving its original spacing/case. Used to
/// detect whether a name already carries its size and to lift the size out of
/// SKU selectors and product URLs.
#[allow(clippy::cognitive_complexity)] // direct move; scanner shape pre-dates the split
pub fn find_size_in_text(text: &str) -> Option<String> {
    let chars: Vec<char> = text.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        if !chars[i].is_ascii_digit() {
            i += 1;
            continue;
        }
        let num_start = i;
        while i < chars.len() && chars[i].is_ascii_digit() {
            i += 1;
        }
        let mut j = i;
        if j < chars.len() && chars[j].is_whitespace() {
            j += 1;
        }
        let unit_start = j;
        while j < chars.len() && chars[j].is_ascii_alphabetic() {
            j += 1;
        }
        if unit_start < j && is_size_unit(&chars[unit_start..j].iter().collect::<String>()) {
            let matched: String = chars[num_start..j].iter().collect();
            return Some(collapse_whitespace(&matched));
        }
        i = j;
    }
    None
}

/// Whether `name` already carries a size (number + unit).
pub fn has_size(name: &str) -> bool {
    find_size_in_text(name).is_some()
}

/// Whether `name` ends in a bare number (e.g. `edp 50`) with no unit.
pub fn has_trailing_bare_number(name: &str) -> bool {
    name.split_whitespace()
        .next_back()
        .is_some_and(|token| !token.is_empty() && token.chars().all(|c| c.is_ascii_digit()))
}

/// Lifts the product size out of a product URL slug (e.g. `...-100ml-...`).
pub fn size_from_url(url: &str) -> Option<String> {
    find_size_in_text(url)
}

#[cfg(test)]
#[allow(clippy::cognitive_complexity)]
mod tests {
    use super::*;

    #[test]
    fn sizes_behave() {
        assert_eq!(find_size_in_text("Dylan Blush Pink EDP 100 ml"), Some("100 ml".into()));
        assert_eq!(find_size_in_text("Crystal Emerald EDP"), None);
        assert!(has_size("Blue Jeans EDT 75 ml"));
        assert!(!has_size("Funny EDT Ed. Limitada"));
        assert!(has_trailing_bare_number("light blue homme edp 50"));
        assert!(!has_trailing_bare_number("One Million EDT"));
        assert_eq!(
            size_from_url("fresh-gold-edp-precio-promocional-100ml/p"),
            Some("100ml".into())
        );
    }
}
