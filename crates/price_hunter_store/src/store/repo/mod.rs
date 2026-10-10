use anyhow::{Context, Result};
use serde::Deserialize;
use serde::de::DeserializeOwned;

use super::Store;
use price_hunter_domain::text::escape_filter;
use price_hunter_domain::error::PriceStoreError;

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

    /// Lists the record ids in `collection` referencing `provider_product_id`,
    /// paginating `per_page=100` at a time. Goes through the pooled agent so
    /// a delete run stays on one TCP connection.
    pub(crate) fn list_related_ids(
        &self,
        collection: &'static str,
        provider_product_id: &str,
    ) -> Result<Vec<String>> {
        let base = format!(
            "{}/api/collections/{}/records",
            self.client.base_url, collection
        );
        let token = self
            .client
            .auth_token
            .as_deref()
            .context("not authenticated to PocketBase")?;
        let filter = format!(
            "provider_product_id='{}'",
            escape_filter(provider_product_id)
        );
        let mut ids = Vec::new();
        let mut page = 1;
        loop {
            let mut url = url::Url::parse(&base).context("could not parse records url")?;
            url.query_pairs_mut()
                .append_pair("perPage", "100")
                .append_pair("page", &page.to_string())
                .append_pair("filter", &filter);
            let res = self
                .agent
                .get(url.as_str())
                .set("Authorization", token)
                .call()
                .map_err(|e| anyhow::anyhow!("could not list {collection}: {e}"))?;
            let list: IdListResponse = res
                .into_json()
                .map_err(|e| anyhow::anyhow!("could not parse {collection} rows: {e}"))?;
            let count = list.items.len();
            ids.extend(list.items.into_iter().map(|row| row.id));
            if count < 100 {
                break;
            }
            page += 1;
        }
        Ok(ids)
    }

    /// Deletes one record through the pooled agent (not the SDK's one-shot
    /// HTTP calls) so the many requests of a delete run reuse a single TCP
    /// connection instead of exhausting the OS ephemeral port range. A 404
    /// counts as success (the row is already gone).
    pub(crate) fn agent_destroy(&self, collection: &'static str, id: &str) -> Result<()> {
        let url = format!(
            "{}/api/collections/{}/records/{id}",
            self.client.base_url, collection
        );
        let token = self
            .client
            .auth_token
            .as_deref()
            .context("not authenticated to PocketBase")?;
        match self.agent.delete(&url).set("Authorization", token).call() {
            Ok(_) => Ok(()),
            Err(ureq::Error::Status(status, response)) => {
                if status == 404 {
                    return Ok(());
                }
                let detail = response.into_string().unwrap_or_default();
                Err(anyhow::anyhow!(
                    "could not delete {collection} row {id}: HTTP {status} body: {detail}"
                ))
            }
            Err(e) => Err(anyhow::anyhow!(
                "could not delete {collection} row {id}: {e}"
            )),
        }
    }
}

/// Page shape of a generic list response used to collect related row ids.
#[derive(Deserialize)]
struct IdListResponse {
    items: Vec<IdItem>,
}

#[derive(Deserialize)]
struct IdItem {
    id: String,
}
