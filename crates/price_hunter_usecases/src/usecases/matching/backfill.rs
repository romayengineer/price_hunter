//! Backfill helpers for fuzzy matching: score candidate pairs and store
//! those at or above `MIN_SCORE`.

use std::collections::HashSet;

use price_hunter_matching::{MIN_SCORE, MatchCandidate, dice_normalized};
use price_hunter_matching::{PreparedProduct, PreparedProvider};
use price_hunter_model::{MatchInsert, PriceStoreError, ProductRow, ProviderProductRow};

use crate::ports::MatchStore;
use crate::reporter::Reporter;

/// Scores and stores candidate pairs from [`plan_candidates`](price_hunter_matching::plan_candidates),
/// one insert at a time. Only pairs scored at or above `MIN_SCORE` are written and
/// appended to `candidates`. Each new score is written immediately so a crash
/// never loses progress.
pub(crate) struct CandidateBackfill<'a, S: MatchStore> {
    pub(crate) store: &'a S,
    pub(crate) provider_products: &'a [ProviderProductRow],
    pub(crate) products: &'a [ProductRow],
    pub(crate) prepared_providers: &'a [PreparedProvider],
    pub(crate) prepared_products: &'a [PreparedProduct],
    pub(crate) stored_pairs: &'a mut HashSet<(String, String)>,
    pub(crate) candidates: &'a mut Vec<MatchCandidate>,
    pub(crate) reporter: &'a mut dyn Reporter,
}

impl<S: MatchStore> CandidateBackfill<'_, S> {
    /// Scores every `(provider_index, product_index)` pair and returns how
    /// many comparison rows were stored.
    pub(crate) fn run(&mut self, pairs: &[(usize, usize)]) -> Result<usize, PriceStoreError> {
        let total = pairs.len();
        let mut computed = 0;
        for (done, (pp_index, product_index)) in pairs.iter().enumerate() {
            let pp = &self.provider_products[*pp_index];
            let product = &self.products[*product_index];
            let score = dice_normalized(
                &self.prepared_providers[*pp_index].name,
                &self.prepared_products[*product_index].name,
            );
            computed += self.store_pair(&pp.id, &product.id, score)?;
            self.reporter.progress(done + 1, total);
        }
        self.reporter.progress(total, total);
        self.reporter.finish();
        Ok(computed)
    }

    /// Stores one scored pair unless it is already stored (see [`store_pair`]
    /// for the free function logic).
    pub(crate) fn store_pair(
        &mut self,
        provider_product_id: &str,
        product_id: &str,
        score: f64,
    ) -> Result<usize, PriceStoreError> {
        store_pair(
            self.store,
            provider_product_id,
            product_id,
            score,
            self.stored_pairs,
            self.candidates,
        )
    }
}

/// Stores one scored pair unless it is already stored. Pairs at or above
/// `MIN_SCORE` are written immediately and appended to `candidates`; weaker
/// pairs are scored but not stored. Returns 1 when a new match row was
/// created, 0 otherwise (already cached, or scored below the threshold).
pub(crate) fn store_pair(
    store: &impl MatchStore,
    provider_product_id: &str,
    product_id: &str,
    score: f64,
    stored_pairs: &mut HashSet<(String, String)>,
    candidates: &mut Vec<MatchCandidate>,
) -> Result<usize, PriceStoreError> {
    let pair = (
        provider_product_id.to_string(),
        product_id.to_string(),
    );
    if stored_pairs.contains(&pair) {
        return Ok(0);
    }
    // Only comparisons at or above `MIN_SCORE` are worth keeping: weaker
    // scores are recomputed on a later run instead of accumulating in
    // `provider_product_matches`.
    let created = if score >= MIN_SCORE {
        matches!(
            store.create_match(&pair.0, &pair.1, score)?,
            MatchInsert::Created
        )
    } else {
        false
    };
    stored_pairs.insert(pair);
    if score >= MIN_SCORE {
        candidates.push(MatchCandidate {
            provider_product_id: provider_product_id.to_string(),
            product_id: product_id.to_string(),
            score,
        });
    }
    Ok(usize::from(created))
}
