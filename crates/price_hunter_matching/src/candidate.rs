//! Match candidates: score thresholds, the scored-pair record, and the
//! greedy within-group assignment.

/// Minimum score for a provider product to be linked to a canonical product.
pub const MIN_SCORE: f64 = 0.6;

/// Minimum `brand_coverage` for a provider product name to be assigned a
/// brand: every token of the brand must appear in the name.
pub const BRAND_MIN_SCORE: f64 = 1.0;

/// Joins brand and name into one comparison string, skipping empties.
/// The parts are space-separated so the token-based normalization in
/// `similarity` treats them as one order-insensitive bag of tokens.
pub fn full_name(brand: &str, name: &str) -> String {
    [brand, name]
        .into_iter()
        .map(str::trim)
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

/// One scored (provider product, canonical product) comparison.
#[derive(Clone, Debug, PartialEq)]
pub struct MatchCandidate {
    /// The provider product's id.
    pub provider_product_id: String,
    /// The canonical product's id.
    pub product_id: String,
    /// The similarity score (0.0–1.0).
    pub score: f64,
}

/// Builds a [`MatchCandidate`] from stored row parts (provider product id,
/// canonical product id, score).
pub fn match_candidate(
    provider_product_id: &str,
    product_id: &str,
    score: f64,
) -> MatchCandidate {
    MatchCandidate {
        provider_product_id: provider_product_id.to_string(),
        product_id: product_id.to_string(),
        score,
    }
}

/// Greedily assigns canonical products to provider products within one
/// provider group: sorts candidates by score (highest first) and claims a
/// provider product iff it is not yet assigned and the product has not already
/// been claimed by another provider product in the group. Returns the winning
/// candidates.
pub fn assign_group(candidates: &[MatchCandidate]) -> Vec<MatchCandidate> {
    let mut sorted = candidates.to_vec();
    sorted.sort_by(|a, b| {
        b.score
            .partial_cmp(&a.score)
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    let mut claimed_products: Vec<String> = Vec::new();
    let mut winners = Vec::new();
    for candidate in sorted {
        let product_claimed = claimed_products.contains(&candidate.product_id);
        let provider_assigned = winners
            .iter()
            .any(|w: &MatchCandidate| w.provider_product_id == candidate.provider_product_id);
        if !product_claimed && !provider_assigned {
            claimed_products.push(candidate.product_id.clone());
            winners.push(candidate);
        }
    }
    winners
}
