use anyhow::{Context, Result};

use price_hunter_matching::{MIN_SCORE, MatchCandidate, match_candidate};
use price_hunter_model::{PriceStoreError, ProviderMatchRow, ProviderProductRow};

use crate::store::Store;
use crate::store::tables::PROVIDER_PRODUCT_MATCHES_COLLECTION;

use super::super::to_request;
use super::bulk::ParallelMatchLoader;

/// Reads of stored match rows.
///
/// One reason to change: which subset of `provider_product_matches` is read
/// and how candidates are shaped for linking.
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
            self.client.base_url, PROVIDER_PRODUCT_MATCHES_COLLECTION
        );
        let token = self
            .client
            .auth_token
            .as_deref()
            .context("not authenticated to PocketBase")
            .map_err(to_request)?
            .to_owned();
        let pp_ids: Vec<String> = provider_products.iter().map(|p| p.id.clone()).collect();
        ParallelMatchLoader::load(&base, &token, &pp_ids)
    }
}

/// Fetches all stored match rows for one provider product using the unique
/// index (a provider product maps to at most `products` rows, so a single
/// `per_page=500` request covers it).
pub(crate) fn fetch_pp_matches(
    agent: &ureq::Agent,
    base: &str,
    token: &str,
    provider_product_id: &str,
) -> Result<Vec<ProviderMatchRow>> {
    use price_hunter_text::escape_filter;

    use crate::store::tables::MatchListResponse;

    let filter = format!(
        "provider_product_id='{}'",
        escape_filter(provider_product_id)
    );
    let mut url = url::Url::parse(base).context("could not parse records url")?;
    url.query_pairs_mut()
        .append_pair("perPage", "500")
        .append_pair("filter", &filter);
    let res = agent
        .get(url.as_str())
        .set("Authorization", token)
        .call()
        .map_err(|e| anyhow::anyhow!("could not list matches: {e}"))?;
    let list: MatchListResponse = res
        .into_json()
        .map_err(|e| anyhow::anyhow!("could not parse matches: {e}"))?;
    Ok(list.items)
}
