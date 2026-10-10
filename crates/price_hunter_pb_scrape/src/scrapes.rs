use anyhow::Result;

use price_hunter_model::iso8601;

use crate::PbScraper;
use price_hunter_pb_repo::tables::{SCRAPES_COLLECTION, ScrapePayload, ScrapeRow};

impl PbScraper {
    /// Inserts one `scrapes` row for a persistence pass and returns its id.
    pub(super) fn create_scrape(
        &self,
        url: &str,
        captured_at: u64,
        capture_path: &str,
        provider_id: &str,
        product_count: usize,
        container_class: &str,
    ) -> Result<ScrapeRow> {
        let row = self.pb.post_json::<ScrapeRow>(
            &self.pb.collection_url(SCRAPES_COLLECTION),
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
