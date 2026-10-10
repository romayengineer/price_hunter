use anyhow::Result;

use price_hunter_model::ProviderRow;

use crate::PbScraper;
use price_hunter_text::escape_filter;
use price_hunter_pb_repo::tables::{PROVIDERS_COLLECTION, ProviderPayload};
use price_hunter_pb_client::Page;

impl PbScraper {
    /// Returns the existing provider for `domain` or creates it (name = domain,
    /// enabled = true).
    pub(crate) fn ensure_provider(&self, domain: &str) -> Result<ProviderRow> {
        let filter = format!("domain='{}'", escape_filter(domain));
        let url = self.pb.records_url(PROVIDERS_COLLECTION, Some(&filter), 1)?;
        let page = self.pb.get_json::<Page<ProviderRow>>(&url)?;
        if let Some(row) = page.items.into_iter().next() {
            return Ok(row);
        }
        let created = self.pb.post_json::<ProviderRow>(
            &self.pb.collection_url(PROVIDERS_COLLECTION),
            &serde_json::to_string(&ProviderPayload {
                domain: domain.to_string(),
                name: domain.to_string(),
                enabled: true,
            })?,
        )?;
        Ok(ProviderRow {
            id: created.id,
            domain: domain.to_string(),
            name: domain.to_string(),
            enabled: true,
            default_currency: None,
        })
    }
}
