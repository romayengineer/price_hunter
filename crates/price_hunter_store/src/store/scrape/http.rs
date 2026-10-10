use anyhow::Result;
use serde::de::DeserializeOwned;

use super::super::Store;

// Pooled HTTP surface: thin delegates to the shared `PbClient` transport so
// every call site keeps working while the URL/auth/pagination mechanics live
// in exactly one crate (`price_hunter_pb_client`).

impl Store {
    /// The base `.../api/collections/{collection}/records` URL.
    pub(crate) fn collection_url(&self, collection: &str) -> String {
        self.pb.collection_url(collection)
    }

    /// A `.../records/{id}` URL.
    pub(crate) fn record_url(&self, collection: &str, id: &str) -> String {
        self.pb.record_url(collection, id)
    }

    /// A records URL with an optional filter and page size (page 1).
    pub(crate) fn records_url(
        &self,
        collection: &str,
        filter: Option<&str>,
        per_page: usize,
    ) -> Result<String> {
        self.pb.records_url(collection, filter, per_page)
    }

    /// A records URL with an optional filter, page size and page number.
    pub(crate) fn records_url_paged(
        &self,
        collection: &str,
        filter: Option<&str>,
        per_page: usize,
        page: usize,
    ) -> Result<String> {
        self.pb.records_url_paged(collection, filter, per_page, page)
    }

    /// A records URL with a `sort` parameter.
    pub(crate) fn records_url_sorted(
        &self,
        collection: &str,
        filter: &str,
        sort: &str,
        per_page: usize,
    ) -> Result<String> {
        self.pb.records_url_sorted(collection, filter, sort, per_page)
    }

    /// Pooled GET that deserializes the JSON response.
    pub(crate) fn agent_get_json<T: DeserializeOwned>(&self, url: &str) -> Result<T> {
        self.pb.get_json(url)
    }

    /// Pooled POST that deserializes the JSON response.
    pub(crate) fn agent_post_json<T: DeserializeOwned>(&self, url: &str, body: &str) -> Result<T> {
        self.pb.post_json(url, body)
    }

    /// Pooled PATCH that deserializes the JSON response.
    pub(crate) fn agent_patch_json<T: DeserializeOwned>(&self, url: &str, body: &str) -> Result<T> {
        self.pb.patch_json(url, body)
    }

    /// Pooled DELETE; a 404 counts as success.
    pub(crate) fn agent_delete(&self, url: &str) -> Result<()> {
        self.pb.delete(url)
    }
}
