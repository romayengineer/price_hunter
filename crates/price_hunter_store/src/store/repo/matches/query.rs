use price_hunter_matching::{MIN_SCORE, MatchCandidate, match_candidate};
use price_hunter_model::{PriceStoreError, ProviderMatchRow, ProviderProductRow};

use price_hunter_pb_client::ParallelMatchLoader;

use crate::store::Store;
use crate::store::tables::PROVIDER_PRODUCT_MATCHES_COLLECTION;

use super::super::to_request;

/// Reads of stored match rows.
///
/// One reason to change: which subset of `provider_product_matches` is read
/// and how candidates are shaped for linking. Transport fan-out lives in
/// `price_hunter_pb_client`.
impl Store {
    /// Loads every stored comparison at or above `MIN_SCORE` as linking
    /// candidates (filtered server-side).
    pub(crate) fn query_above_threshold_candidates(
        &self,
    ) -> Result<Vec<MatchCandidate>, PriceStoreError> {
        let filter = format!("score>={MIN_SCORE}");
        let rows = self
            .list_all::<ProviderMatchRow>(
                PROVIDER_PRODUCT_MATCHES_COLLECTION,
                Some(&filter),
                None,
                500,
            )
            .map_err(to_request)?;
        Ok(rows
            .into_iter()
            .map(|r| match_candidate(&r.provider_product_id, &r.product_id, r.score))
            .collect())
    }

    /// Lists every stored match for the given provider products via parallel
    /// per-product indexed queries.
    pub(crate) fn query_all_matches(
        &self,
        provider_products: &[ProviderProductRow],
    ) -> Result<Vec<ProviderMatchRow>, PriceStoreError> {
        let base = format!(
            "{}/api/collections/{}/records",
            self.pb().base_url(),
            PROVIDER_PRODUCT_MATCHES_COLLECTION
        );
        let pp_ids: Vec<String> = provider_products.iter().map(|p| p.id.clone()).collect();
        ParallelMatchLoader::load(&base, self.pb().token(), &pp_ids)
    }
}
