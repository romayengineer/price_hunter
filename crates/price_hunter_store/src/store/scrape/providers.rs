use anyhow::Result;

use price_hunter_domain::time::iso8601;
use price_hunter_domain::model::ProviderRow;

use super::super::Store;
use price_hunter_domain::text::escape_filter;
use super::super::tables::{
    PROVIDERS_COLLECTION, ProviderPayload, SCRAPES_COLLECTION, ScrapePayload, ScrapeRow,
};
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

    pub(super) fn create_scrape(
        &self,
        url: &str,
        captured_at: u64,
        capture_path: &str,
        provider_id: &str,
        product_count: usize,
        container_class: &str,
    ) -> Result<ScrapeRow> {
        let row = self.agent_post_json::<ScrapeRow>(
            &self.collection_url(SCRAPES_COLLECTION),
            &serde_json::to_string(&ScrapePayload {
                provider_id: provider_id.to_string(),
                url: url.to_string(),
                scraped_at: iso8601(captured_at),
                status: "success".to_string(),
                capture_path: capture_path.to_string(),
                product_count,
                container_class: container_class.to_string(),
            })?,
        )?;
        Ok(ScrapeRow { id: row.id })
    }
}
