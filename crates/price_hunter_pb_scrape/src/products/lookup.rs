use std::collections::HashMap;

use anyhow::Result;

use price_hunter_model::ProviderProductRow;
use price_hunter_text::escape_filter;

use crate::PbScraper;
use price_hunter_pb_repo::tables::PROVIDER_PRODUCTS_COLLECTION;

use price_hunter_pb_client::Page;

/// Name/URL indexes over one provider's existing `provider_products` rows.
pub(crate) struct ProductIndex<'a> {
    /// Existing rows keyed by enriched name.
    pub(crate) by_name: HashMap<&'a str, &'a ProviderProductRow>,
    /// Existing rows with a non-empty URL, keyed by URL.
    pub(crate) by_url: HashMap<&'a str, &'a ProviderProductRow>,
}

impl<'a> ProductIndex<'a> {
    /// Builds the name/URL indexes over `existing`.
    pub(crate) fn build(existing: &'a [ProviderProductRow]) -> Self {
        Self {
            by_name: existing.iter().map(|r| (r.name.as_str(), r)).collect(),
            by_url: existing
                .iter()
                .filter(|r| !r.provider_product_url.is_empty())
                .map(|r| (r.provider_product_url.as_str(), r))
                .collect(),
        }
    }
}

impl PbScraper {
    /// Lists every `provider_products` row for `provider_id`, paginated, via the
    /// pooled agent.
    ///
    /// One reason to change: how the `(provider_id, name/url)` lookup set is
    /// loaded (pagination/filter).
    pub(super) fn list_provider_products(&self, provider_id: &str) -> Result<Vec<ProviderProductRow>> {
        let filter = format!("provider_id='{}'", escape_filter(provider_id));
        let mut items = Vec::new();
        let mut page = 1;
        loop {
            let url =
                self.pb.records_url_paged(PROVIDER_PRODUCTS_COLLECTION, Some(&filter), 100, page)?;
            let loaded = self.pb.get_json::<Page<ProviderProductRow>>(&url)?;
            let count = loaded.items.len();
            items.extend(loaded.items);
            if count < 100 {
                break;
            }
            page += 1;
        }
        Ok(items)
    }
}
