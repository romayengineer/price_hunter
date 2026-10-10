use anyhow::{Context, Result};
use serde::de::DeserializeOwned;

use super::Store;
use price_hunter_model::PriceStoreError;

mod brands;
mod matches;
mod prices;
mod products;
mod providers;

/// Maps an `anyhow` failure at the infrastructure boundary into the domain
/// port error (the domain crate itself stays `anyhow`-free).
pub(crate) fn to_request(e: anyhow::Error) -> PriceStoreError {
    PriceStoreError::Request(format!("{e:#}"))
}

impl Store {
    /// Lists every record of `collection` with an optional filter and sort,
    /// paginating `per_page` rows at a time until the collection is exhausted.
    /// Keeps the page/per_page loop in one place instead of duplicating it in
    /// every bulk-loading path.
    pub(crate) fn list_all<T>(
        &self,
        collection: &'static str,
        filter: Option<&str>,
        sort: Option<&str>,
        per_page: usize,
    ) -> Result<Vec<T>>
    where
        T: Default + DeserializeOwned,
    {
        let mut items = Vec::new();
        let mut page = 1;
        loop {
            let mut builder = self
                .client
                .records(collection)
                .list()
                .page(page)
                .per_page(per_page as i32);
            if let Some(filter) = filter {
                builder = builder.filter(filter);
            }
            if let Some(sort) = sort {
                builder = builder.sort(sort);
            }
            let result = builder
                .call::<T>()
                .with_context(|| format!("could not list {collection}"))?;
            let count = result.items.len();
            items.extend(result.items);
            if count < per_page {
                break;
            }
            page += 1;
        }
        Ok(items)
    }

    /// Deletes every row in `collection` that references `provider_product_id`
    /// (used to cascade-remove prices, images and match rows when a provider
    /// product is deleted).
    pub(crate) fn delete_related(
        &self,
        collection: &'static str,
        provider_product_id: &str,
    ) -> Result<()> {
        for id in self.list_related_ids(collection, provider_product_id)? {
            self.agent_destroy(collection, &id)?;
        }
        Ok(())
    }

    /// Lists the record ids in `collection` referencing `provider_product_id`
    /// via the pooled transport (one TCP connection for a whole delete run).
    pub(crate) fn list_related_ids(
        &self,
        collection: &'static str,
        provider_product_id: &str,
    ) -> Result<Vec<String>> {
        self.pb.list_related_ids(collection, provider_product_id)
    }

    /// Deletes one record through the pooled transport (404 counts as
    /// success).
    pub(crate) fn agent_destroy(&self, collection: &'static str, id: &str) -> Result<()> {
        self.pb.destroy(collection, id)
    }
}
