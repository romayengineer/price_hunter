//! Store for fuzzy-match comparisons.
//!
//! One reason to change: how comparison rows are cached and linked.

use price_hunter_matching::MatchCandidate;
use price_hunter_model::{MatchInsert, PriceStoreError, ProviderMatchRow, ProviderProductRow};

/// Store for fuzzy-match comparisons.
pub trait MatchStore {
    /// Loads every stored comparison at or above `MIN_SCORE` as linking
    /// candidates (filtered server-side, so it stays small even as the full
    /// comparison cache grows to millions of rows).
    fn list_above_threshold_candidates(&self) -> Result<Vec<MatchCandidate>, PriceStoreError>;

    /// Lists every stored match for the given provider products.
    fn list_all_matches(
        &self,
        provider_products: &[ProviderProductRow],
    ) -> Result<Vec<ProviderMatchRow>, PriceStoreError>;

    /// Writes one comparison row, reporting whether it was created or already
    /// existed (unique index).
    fn create_match(
        &self,
        provider_product_id: &str,
        product_id: &str,
        score: f64,
    ) -> Result<MatchInsert, PriceStoreError>;

    /// Nulls out `product_id` on every provider product so linking can be
    /// recomputed from the stored comparison cache.
    fn unlink_all(&self, provider_products: &[ProviderProductRow]) -> Result<(), PriceStoreError>;

    /// Links a winning provider product to its canonical product and marks the
    /// match row as confirmed.
    fn link_product(&self, winner: &MatchCandidate) -> Result<(), PriceStoreError>;
}
