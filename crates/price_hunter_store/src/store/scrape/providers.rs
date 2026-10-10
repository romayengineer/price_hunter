use anyhow::Result;

use price_hunter_model::ProviderRow;

use super::super::Store;
use price_hunter_text::escape_filter;
use super::super::tables::{PROVIDERS_COLLECTION, ProviderPayload};
use super::Page;

impl Store {
    /// Returns the existing provider for `domain` or creates it (name = domain,
    /// enabled = true).
    pub(crate) fn ensure_provider(&self, domain: &str) -> Result<ProviderRow> {
        let filter = format!("domain='{}'", escape_filter(domain));
        let url = self.records_url(PROVIDERS_COLLECTION, Some(&filter), 1)?;
        let page = self.agent_get_json::<Page<ProviderRow>>(&url)?;
        if let Some(row) = page.items.into_iter().next() {
            return Ok(row);
        }
        let created = self.agent_post_json::<ProviderRow>(
            &self.collection_url(PROVIDERS_COLLECTION),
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
