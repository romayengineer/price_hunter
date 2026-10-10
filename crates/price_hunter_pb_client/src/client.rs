//! Pooled PocketBase HTTP client: URL building plus authenticated
//! GET/POST/PATCH/DELETE over one keep-alive `ureq::Agent`.
//!
//! One reason to change: transport mechanics. Callers pass collection names
//! and JSON bodies; mapping stays with them.

use anyhow::{Context, Result};
use serde::de::DeserializeOwned;

/// Generic page shape of a pooled list response.
#[derive(serde::Deserialize)]
pub struct Page<T> {
    /// Rows on this page.
    pub items: Vec<T>,
}

/// Page shape used to collect related row ids.
#[derive(serde::Deserialize)]
struct IdListResponse {
    /// Rows on this page.
    items: Vec<IdItem>,
}

/// Minimal id row.
#[derive(serde::Deserialize)]
struct IdItem {
    /// Record id.
    id: String,
}

/// Pooled transport for the PocketBase Record API.
pub struct PbClient {
    base_url: String,
    token: String,
    agent: ureq::Agent,
}

impl PbClient {
    /// Builds a pooled client for `base_url` with an already-acquired `token`.
    pub fn new(base_url: &str, token: &str) -> Self {
        Self {
            base_url: base_url.to_string(),
            token: token.to_string(),
            agent: ureq::Agent::new(),
        }
    }

    /// The PocketBase base URL (tests, match fan-out).
    pub fn base_url(&self) -> &str {
        &self.base_url
    }

    /// The auth token sent as `Authorization` header.
    pub fn token(&self) -> &str {
        &self.token
    }

    /// The base `.../api/collections/{collection}/records` URL.
    pub fn collection_url(&self, collection: &str) -> String {
        format!("{}/api/collections/{collection}/records", self.base_url)
    }

    /// A `.../records/{id}` URL.
    pub fn record_url(&self, collection: &str, id: &str) -> String {
        format!("{}/{id}", self.collection_url(collection))
    }

    /// A records URL with an optional filter and page size (page 1).
    pub fn records_url(
        &self,
        collection: &str,
        filter: Option<&str>,
        per_page: usize,
    ) -> Result<String> {
        self.records_url_paged(collection, filter, per_page, 1)
    }

    /// A records URL with an optional filter, page size and page number.
    pub fn records_url_paged(
        &self,
        collection: &str,
        filter: Option<&str>,
        per_page: usize,
        page: usize,
    ) -> Result<String> {
        let mut url = url::Url::parse(&self.collection_url(collection))
            .context("could not parse records url")?;
        url.query_pairs_mut()
            .append_pair("perPage", &per_page.to_string());
        url.query_pairs_mut().append_pair("page", &page.to_string());
        if let Some(filter) = filter {
            url.query_pairs_mut().append_pair("filter", filter);
        }
        Ok(url.to_string())
    }

    /// A records URL with a `sort` parameter.
    pub fn records_url_sorted(
        &self,
        collection: &str,
        filter: &str,
        sort: &str,
        per_page: usize,
    ) -> Result<String> {
        let mut url = url::Url::parse(&self.collection_url(collection))
            .context("could not parse records url")?;
        url.query_pairs_mut()
            .append_pair("perPage", &per_page.to_string());
        url.query_pairs_mut().append_pair("page", "1");
        url.query_pairs_mut().append_pair("filter", filter);
        url.query_pairs_mut().append_pair("sort", sort);
        Ok(url.to_string())
    }

    /// Pooled GET that deserializes the JSON response.
    pub fn get_json<T: DeserializeOwned>(&self, url: &str) -> Result<T> {
        let res = self
            .agent
            .get(url)
            .set("Authorization", &self.token)
            .call()
            .map_err(|e| anyhow::anyhow!("GET {url}: {e}"))?;
        res.into_json()
            .map_err(|e| anyhow::anyhow!("GET {url}: bad JSON: {e}"))
    }

    /// Pooled POST that deserializes the JSON response.
    pub fn post_json<T: DeserializeOwned>(&self, url: &str, body: &str) -> Result<T> {
        let res = self
            .agent
            .post(url)
            .set("Authorization", &self.token)
            .set("Content-Type", "application/json")
            .send_string(body)
            .map_err(|e| anyhow::anyhow!("POST {url}: {e}"))?;
        res.into_json()
            .map_err(|e| anyhow::anyhow!("POST {url}: bad JSON: {e}"))
    }

    /// Pooled POST returning the raw response outcome so callers can
    /// distinguish unique-violation 400s from other failures. The error is
    /// boxed (`ureq::Error` is 272 bytes).
    pub fn post_raw(&self, url: &str, body: &str) -> Result<ureq::Response, Box<ureq::Error>> {
        self.agent
            .post(url)
            .set("Authorization", &self.token)
            .set("Content-Type", "application/json")
            .send_string(body)
            .map_err(Box::new)
    }

    /// Pooled PATCH that deserializes the JSON response.
    pub fn patch_json<T: DeserializeOwned>(&self, url: &str, body: &str) -> Result<T> {
        let res = self
            .agent
            .patch(url)
            .set("Authorization", &self.token)
            .set("Content-Type", "application/json")
            .send_string(body)
            .map_err(|e| anyhow::anyhow!("PATCH {url}: {e}"))?;
        res.into_json()
            .map_err(|e| anyhow::anyhow!("PATCH {url}: bad JSON: {e}"))
    }

    /// Pooled DELETE; a 404 counts as success (the row is already gone).
    pub fn delete(&self, url: &str) -> Result<()> {
        match self.agent.delete(url).set("Authorization", &self.token).call() {
            Ok(_) => Ok(()),
            Err(ureq::Error::Status(status, response)) => {
                if status == 404 {
                    return Ok(());
                }
                let detail = response.into_string().unwrap_or_default();
                Err(anyhow::anyhow!(
                    "DELETE {url}: HTTP {status} body: {detail}"
                ))
            }
            Err(e) => Err(anyhow::anyhow!("DELETE {url}: {e}")),
        }
    }

    /// Lists the record ids in `collection` referencing `provider_product_id`,
    /// paginating `per_page=100` at a time on the pooled connection.
    pub fn list_related_ids(
        &self,
        collection: &'static str,
        provider_product_id: &str,
    ) -> Result<Vec<String>> {
        use price_hunter_text::escape_filter;

        let filter = format!(
            "provider_product_id='{}'",
            escape_filter(provider_product_id)
        );
        let mut ids = Vec::new();
        let mut page = 1;
        loop {
            let url = self.records_url_paged(collection, Some(&filter), 100, page)?;
            let list: IdListResponse = self.get_json(&url).map_err(|e| {
                anyhow::anyhow!("could not list {collection}: {e:#}")
            })?;
            let count = list.items.len();
            ids.extend(list.items.into_iter().map(|row| row.id));
            if count < 100 {
                break;
            }
            page += 1;
        }
        Ok(ids)
    }

    /// Deletes one record through the pooled agent (404 counts as success).
    pub fn destroy(&self, collection: &'static str, id: &str) -> Result<()> {
        self.delete(&self.record_url(collection, id))
            .map_err(|e| anyhow::anyhow!("could not delete {collection} row {id}: {e:#}"))
    }
}
