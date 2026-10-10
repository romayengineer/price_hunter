use anyhow::{Context, Result};

use price_hunter_matching::MatchCandidate;
use price_hunter_model::{MatchInsert, PriceStoreError, ProviderMatchRow};
use price_hunter_text::escape_filter;

use crate::store::Store;
use crate::store::tables::{
    PROVIDER_PRODUCT_MATCHES_COLLECTION, ProviderMatchPayload,
};

use super::super::to_request;

/// Writes of `provider_product_matches` rows.
///
/// One reason to change: how comparison rows are inserted/confirmed over HTTP.
impl Store {
    /// Writes one `provider_product_matches` row for a computed comparison so
    /// the score survives a crash even if the rest of the run does not. A pair
    /// that already exists (unique index) is reported as `AlreadyExists`
    /// instead of failing, so a concurrent `-match-products` run can't abort
    /// this one with a 400.
    ///
    /// Uses the pooled agent (not the SDK's one-shot HTTP calls) so hundreds of
    /// thousands of sequential inserts reuse a single TCP connection instead
    /// of exhausting the OS ephemeral port range.
    pub(crate) fn write_match(
        &self,
        provider_product_id: &str,
        product_id: &str,
        score: f64,
    ) -> Result<MatchInsert, PriceStoreError> {
        let url = format!(
            "{}/api/collections/{}/records",
            self.client.base_url, PROVIDER_PRODUCT_MATCHES_COLLECTION
        );
        let token = self
            .client
            .auth_token
            .as_deref()
            .context("not authenticated to PocketBase")
            .map_err(to_request)?;
        let body = serde_json::to_string(&ProviderMatchPayload {
            provider_product_id: provider_product_id.to_string(),
            product_id: product_id.to_string(),
            score,
            status: "pending".to_string(),
        })
        .context("could not serialize match")
        .map_err(to_request)?;
        let response = self
            .agent
            .post(&url)
            .set("Authorization", token)
            .set("Content-Type", "application/json")
            .send_string(&body);
        match response {
            Ok(response) => {
                if !(200..300).contains(&response.status()) {
                    return Err(PriceStoreError::Request(format!(
                        "could not write match: HTTP {} (pair {provider_product_id} x {product_id})",
                        response.status()
                    )));
                }
                Ok(MatchInsert::Created)
            }
            Err(ureq::Error::Status(status, response)) => {
                let detail = response.into_string().unwrap_or_default();
                if status == 400 && detail.contains("validation_not_unique") {
                    return Ok(MatchInsert::AlreadyExists);
                }
                Err(PriceStoreError::Request(format!(
                    "could not write match: HTTP {status} body: {detail} (pair {provider_product_id} x {product_id})",
                )))
            }
            Err(e) => Err(PriceStoreError::Request(format!(
                "could not write match: {e}"
            ))),
        }
    }

    /// Marks the match row for `(provider_product_id, product_id)` as
    /// confirmed.
    pub(crate) fn mark_confirmed(&self, winner: &MatchCandidate) -> Result<()> {
        let filter = format!(
            "provider_product_id='{}' && product_id='{}'",
            escape_filter(&winner.provider_product_id),
            escape_filter(&winner.product_id)
        );
        let existing = self
            .client
            .records(PROVIDER_PRODUCT_MATCHES_COLLECTION)
            .list()
            .filter(&filter)
            .per_page(1)
            .call::<ProviderMatchRow>()
            .context("could not look up match")?;
        if let Some(row) = existing.items.into_iter().next() {
            self.client
                .records(PROVIDER_PRODUCT_MATCHES_COLLECTION)
                .update(
                    &row.id,
                    ProviderMatchPayload {
                        provider_product_id: winner.provider_product_id.clone(),
                        product_id: winner.product_id.clone(),
                        score: winner.score,
                        status: "confirmed".to_string(),
                    },
                )
                .call()
                .map_err(|e| anyhow::anyhow!("could not confirm match: {e}"))?;
        }
        Ok(())
    }
}
