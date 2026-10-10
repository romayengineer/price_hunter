use std::collections::HashSet;

use ego_tree::NodeId;
use scraper::Html;

use price_hunter_matching::{brand_coverage, brand_from_name};

use super::heuristic::brand_of;
use super::trusted::trusted_brand_of;

/// Extracts the brand for one card using catalog + trusted path + heuristic +
/// name-split fallback.
pub(crate) fn extract_brand_for_card(
    html: &Html,
    card_id: NodeId,
    name: &str,
    brand_candidates: &[(String, String)],
    trusted: &HashSet<String>,
) -> Option<String> {
    if let Some(t) = trusted_brand_of(html, card_id, trusted) {
        return Some(t);
    }
    if let Some(b) = brand_of(html, card_id) {
        return Some(b);
    }
    brand_from_name(name, brand_candidates)
}

/// Prepends the brand the site renders inside the card (as a separate element)
/// to the extracted name. Names that already carry the brand — every brand
/// token present in the name, case-insensitive — are left unchanged, so
/// sites that repeat the brand in the product title ("…Dove…", "Adidas …")
/// don't get a duplicate.
#[allow(dead_code)]
pub(in crate::detect) fn enrich_name_with_brand(html: &Html, card_id: NodeId, name: String) -> String {
    let Some(brand) = brand_of(html, card_id) else {
        return name;
    };
    if brand_coverage(&name, &brand) >= 1.0 {
        return name;
    }
    format!("{brand} {name}")
}
