use anyhow::Result;

use price_hunter_model::ProviderProductRow;
use price_hunter_text::escape_filter;

use crate::store::Store;
use crate::store::tables::PROVIDER_PRODUCTS_COLLECTION;

use super::super::Page;

impl Store {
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
                self.records_url_paged(PROVIDER_PRODUCTS_COLLECTION, Some(&filter), 100, page)?;
            let loaded = self.agent_get_json::<Page<ProviderProductRow>>(&url)?;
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
