//! Brand helpers: grouping keys, partition checks, token-coverage scoring,
//! and lookup/enrichment against the brand catalog.

use super::candidate::BRAND_MIN_SCORE;
use super::normalize;

/// Canonical key for brand grouping: whitespace-collapsed, case- and
/// accent-folded. Both sides (canonical `products.brand` and the resolved
/// provider brand) go through this function so `"Adidas"` and `"adidas"`
/// land in the same group. Empty input stays empty (= unknown brand).
pub fn brand_key(name: &str) -> String {
    price_hunter_text::ascii_fold(&price_hunter_text::collapse_whitespace(name))
}

/// Whether a (provider product, canonical product) pair survives brand
/// partitioning. Unknown on either side (`None` / `""`) never filters — only
/// two *known, different* brands are excluded. Run `-match-brands` first so
/// provider brands are populated.
pub fn brand_passes(provider_brand: Option<&str>, product_brand: &str) -> bool {
    match provider_brand {
        None | Some("") => true,
        Some(pp) => product_brand.is_empty() || pp == product_brand,
    }
}

/// Fraction of the brand's normalized tokens that appear in `name`
/// (0.0–1.0). Used to detect a brand embedded in a long product name, where
/// Sørensen-Dice scores too low (the brand is a small slice of the whole).
/// Example: `brand_coverage("kevin black edt 100 ml", "kevin") == 1.0`.
pub fn brand_coverage(name: &str, brand: &str) -> f64 {
    let name_tokens: Vec<String> = normalize(name).split(' ').map(str::to_owned).collect();
    let brand_tokens: Vec<String> = normalize(brand).split(' ').map(str::to_owned).collect();
    if brand_tokens.is_empty() {
        return 0.0;
    }
    let present = brand_tokens
        .iter()
        .filter(|t| name_tokens.contains(t))
        .count();
    present as f64 / brand_tokens.len() as f64
}

/// Returns the best-scoring `(candidate_id, candidate_text, score)` for
/// `query` using `score`, above `threshold`. Ties go to the longer candidate
/// (more specific). Used for brand assignment; the product matcher shares the
/// same `normalize`/`similarity` core.
pub fn best_match<'a>(
    query: &str,
    candidates: &'a [(String, String)],
    score: impl Fn(&str, &str) -> f64,
    threshold: f64,
) -> Option<(&'a str, &'a str, f64)> {
    candidates
        .iter()
        .filter_map(|(id, text)| {
            let s = score(query, text);
            (s >= threshold).then_some((id.as_str(), text.as_str(), s))
        })
        .max_by(|a, b| {
            a.2.partial_cmp(&b.2)
                .unwrap_or(std::cmp::Ordering::Equal)
                .then_with(|| a.1.len().cmp(&b.1.len()))
        })
}

/// Like `enrich_name_with_brand` but takes an explicit `brand` value.
/// Returns `(Some(brand), enriched_name)` when a brand was supplied, otherwise
/// `(None, name)`. The brand is prepended only when not already covered.
pub fn enrich_brand_with_opt(name: String, brand: Option<String>) -> (Option<String>, String) {
    let Some(b) = brand else {
        return (None, name);
    };
    if b.trim().is_empty() {
        return (None, name);
    }
    if brand_coverage(&name, &b) >= 1.0 {
        return (Some(b), name);
    }
    let enriched = format!("{b} {name}");
    (Some(b), enriched)
}

/// Tries to split a brand out of `name` via catalog token coverage.
/// Returns the matched catalog brand text (preserving its original case) when
/// every token of a known brand appears in `name`.
pub fn brand_from_name(name: &str, brand_candidates: &[(String, String)]) -> Option<String> {
    best_match(name, brand_candidates, brand_coverage, BRAND_MIN_SCORE)
        .map(|(_, text, _)| text.to_string())
}

/// Whether card brand text looks like a real brand (non-empty, alphanumeric,
/// no confident price, at most 32 chars).
pub fn is_valid_brand_text(text: &str) -> bool {
    use price_hunter_text::contains_confident_price;
    !text.is_empty()
        && text.chars().any(char::is_alphanumeric)
        && !contains_confident_price(text)
        && text.chars().count() <= 32
}
