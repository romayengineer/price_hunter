use anyhow::{Context, Result};
use serde::de::DeserializeOwned;

use super::super::Store;

impl Store {
    // ---- pooled HTTP helpers (persist transport) ----

    /// The base `.../api/collections/{collection}/records` URL.
    pub(crate) fn collection_url(&self, collection: &str) -> String {
        format!(
            "{}/api/collections/{collection}/records",
            self.client.base_url
        )
    }

    /// A `.../records/{id}` URL.
    pub(crate) fn record_url(&self, collection: &str, id: &str) -> String {
        format!("{}/{id}", self.collection_url(collection))
    }

    /// A records URL with an optional filter and page size (page 1).
    pub(crate) fn records_url(
        &self,
        collection: &str,
        filter: Option<&str>,
        per_page: usize,
    ) -> Result<String> {
        self.records_url_paged(collection, filter, per_page, 1)
    }

    /// A records URL with an optional filter, page size and page number.
    pub(crate) fn records_url_paged(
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
    pub(crate) fn records_url_sorted(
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

    /// The auth token for the pooled agent.
    pub(crate) fn auth_token(&self) -> Result<String> {
        self.client
            .auth_token
            .clone()
            .context("not authenticated to PocketBase")
    }

    /// Pooled GET that deserializes the JSON response.
    pub(crate) fn agent_get_json<T: DeserializeOwned>(&self, url: &str) -> Result<T> {
        let token = self.auth_token()?;
        let res = self
            .agent
            .get(url)
            .set("Authorization", &token)
            .call()
            .map_err(|e| anyhow::anyhow!("GET {url}: {e}"))?;
        res.into_json()
            .map_err(|e| anyhow::anyhow!("GET {url}: bad JSON: {e}"))
    }

    /// Pooled POST that deserializes the JSON response.
    pub(crate) fn agent_post_json<T: DeserializeOwned>(&self, url: &str, body: &str) -> Result<T> {
        let token = self.auth_token()?;
        let res = self
            .agent
            .post(url)
            .set("Authorization", &token)
            .set("Content-Type", "application/json")
            .send_string(body)
            .map_err(|e| anyhow::anyhow!("POST {url}: {e}"))?;
        res.into_json()
            .map_err(|e| anyhow::anyhow!("POST {url}: bad JSON: {e}"))
    }

    /// Pooled PATCH that deserializes the JSON response.
    pub(crate) fn agent_patch_json<T: DeserializeOwned>(&self, url: &str, body: &str) -> Result<T> {
        let token = self.auth_token()?;
        let res = self
            .agent
            .patch(url)
            .set("Authorization", &token)
            .set("Content-Type", "application/json")
            .send_string(body)
            .map_err(|e| anyhow::anyhow!("PATCH {url}: {e}"))?;
        res.into_json()
            .map_err(|e| anyhow::anyhow!("PATCH {url}: bad JSON: {e}"))
    }

    /// Pooled DELETE; a 404 counts as success.
    pub(crate) fn agent_delete(&self, url: &str) -> Result<()> {
        let token = self.auth_token()?;
        match self.agent.delete(url).set("Authorization", &token).call() {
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
}
