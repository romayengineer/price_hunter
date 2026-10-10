//! Linking helpers for fuzzy matching: group candidates per provider and
//! assign winners.

use std::collections::HashMap;

use price_hunter_matching::{MatchCandidate, assign_group};
use price_hunter_model::{PriceStoreError, ProviderProductRow};

use crate::ports::MatchStore;

/// Clears `product_id` on every provider product and re-assigns winners
/// from `candidates`. Returns `(matched, provider_products)`.
pub(crate) fn finish_linking(
    store: &impl MatchStore,
    provider_products: &[ProviderProductRow],
    candidates: &[MatchCandidate],
) -> Result<(usize, usize), PriceStoreError> {
    let provider_of: HashMap<&str, &str> = provider_products
        .iter()
        .map(|p| (p.id.as_str(), p.provider_id.as_str()))
        .collect();
    store.unlink_all(provider_products)?;
    let matched = link_winners(store, candidates, &provider_of)?;
    Ok((matched, provider_products.len()))
}

/// Greedily assigns canonical products within each provider group, sets
/// `provider_products.product_id` and marks the winning match row
/// confirmed. Returns the number of provider products linked.
pub(crate) fn link_winners(
    store: &impl MatchStore,
    candidates: &[MatchCandidate],
    provider_of: &HashMap<&str, &str>,
) -> Result<usize, PriceStoreError> {
    let grouped = group_by_provider(candidates, provider_of);
    let mut matched = 0;
    for group in grouped.values() {
        matched += apply_group(store, group)?;
    }
    Ok(matched)
}

/// Groups candidates by their provider id (owned values avoid borrow
/// lifetime juggling).
pub(crate) fn group_by_provider(
    candidates: &[MatchCandidate],
    provider_of: &HashMap<&str, &str>,
) -> HashMap<String, Vec<MatchCandidate>> {
    let mut grouped: HashMap<String, Vec<MatchCandidate>> = HashMap::new();
    for c in candidates {
        if let Some(pid) = provider_of.get(c.provider_product_id.as_str()) {
            grouped
                .entry((*pid).to_string())
                .or_default()
                .push(c.clone());
        }
    }
    grouped
}

/// Assigns and links the winners of one provider group.
pub(crate) fn apply_group(
    store: &impl MatchStore,
    group: &[MatchCandidate],
) -> Result<usize, PriceStoreError> {
    let mut matched = 0;
    for winner in assign_group(group) {
        store.link_product(&winner)?;
        matched += 1;
    }
    Ok(matched)
}
