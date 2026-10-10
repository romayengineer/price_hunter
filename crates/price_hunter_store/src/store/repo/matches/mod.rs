//! Fuzzy-match persistence: reads, parallel bulk loads, writes, linking.
//!
//! The `MatchStore` trait impl lives here and keeps its signatures; each
//! method delegates to the focused submodule that owns its policy:
//! `query` (reads), `bulk` (`ParallelMatchLoader`), `write` (inserts +
//! confirm), `link` (unlink/link).

mod bulk;
mod link;
mod query;
mod write;

// SRP surface: kept as the stable path for callers; no in-crate consumer
// outside the defining modules yet.
#[allow(unused_imports)]
pub(crate) use bulk::ParallelMatchLoader;
#[allow(unused_imports)]
pub(crate) use query::fetch_pp_matches;

use price_hunter_matching::MatchCandidate;
use price_hunter_model::{MatchInsert, PriceStoreError, ProviderMatchRow, ProviderProductRow};
use price_hunter_usecases::ports::MatchStore;

use super::super::Store;

impl MatchStore for Store {
    fn list_above_threshold_candidates(&self) -> Result<Vec<MatchCandidate>, PriceStoreError> {
        self.query_above_threshold_candidates()
    }

    /// Lists every stored match. Loads each provider product's pairs with an
    /// indexed filter query (`provider_product_id=<id>`, ~1-2 ms) instead of
    /// paginating the whole table — a full OFFSET scan takes ~140 ms/page and
    /// scales with the cache size. Requests run in parallel workers, each with
    /// its own agent (ureq pools one connection per host by default, so a
    /// shared agent would serialize the workers).
    fn list_all_matches(
        &self,
        provider_products: &[ProviderProductRow],
    ) -> Result<Vec<ProviderMatchRow>, PriceStoreError> {
        self.query_all_matches(provider_products)
    }

    /// Writes one `provider_product_matches` row for a computed comparison so
    /// the score survives a crash even if the rest of the run does not. A pair
    /// that already exists (unique index) is reported as `AlreadyExists`
    /// instead of failing, so a concurrent `-match-products` run can't abort
    /// this one with a 400.
    ///
    /// Uses the pooled agent (not the SDK's one-shot HTTP calls) so hundreds of
    /// thousands of sequential inserts reuse a single TCP connection instead
    /// of exhausting the OS ephemeral port range.
    fn create_match(
        &self,
        provider_product_id: &str,
        product_id: &str,
        score: f64,
    ) -> Result<MatchInsert, PriceStoreError> {
        self.write_match(provider_product_id, product_id, score)
    }

    /// Nulls out `product_id` on every provider product so linking can be
    /// recomputed from the stored comparison cache. Match rows are kept.
    fn unlink_all(&self, provider_products: &[ProviderProductRow]) -> Result<(), PriceStoreError> {
        self.unlink_all_rows(provider_products)
    }

    /// Links a winning provider product to its canonical product and marks the
    /// match row as confirmed.
    fn link_product(&self, winner: &MatchCandidate) -> Result<(), PriceStoreError> {
        self.link_product_row(winner)
    }
}
