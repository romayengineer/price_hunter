//! `providers` + `scrapes` table shapes.

#![deny(missing_docs)]

use serde::{Deserialize, Serialize};

/// Payload for the `providers` collection.
#[derive(Serialize, Clone)]
pub(crate) struct ProviderPayload {
    /// Provider domain.
    pub(crate) domain: String,
    /// Display name.
    pub(crate) name: String,
    /// Whether the provider is enabled.
    pub(crate) enabled: bool,
}

/// Payload for the `scrapes` collection.
#[derive(Serialize, Clone)]
pub(crate) struct ScrapePayload {
    /// Owning provider id.
    pub(crate) provider_id: String,
    /// Scraped URL.
    pub(crate) url: String,
    /// Scrape timestamp.
    pub(crate) scraped_at: String,
    /// Scrape status.
    pub(crate) status: String,
    /// Capture file path.
    pub(crate) capture_path: String,
    /// Detected product count.
    pub(crate) product_count: usize,
    /// Container CSS class.
    pub(crate) container_class: String,
}

/// Row shape of a `scrapes` record.
#[derive(Deserialize, Debug)]
#[allow(dead_code)]
pub(crate) struct ScrapeRow {
    /// Record id.
    pub(crate) id: String,
}

#[cfg(test)]
#[allow(clippy::cognitive_complexity)]
mod tests {
    use super::*;
    use price_hunter_domain::time::iso8601;

    #[test]
    fn scrape_payload_serializes_detection_fields() {
        let payload = ScrapePayload {
            provider_id: "prov-1".to_string(),
            url: "https://www.parfumerie.com.ar/fragancias".to_string(),
            scraped_at: iso8601(123456),
            status: "success".to_string(),
            capture_path: "captures/www.parfumerie.com.ar/capture-123456.json".to_string(),
            product_count: 2,
            container_class: "products".to_string(),
        };
        let json = serde_json::to_value(&payload).unwrap();
        assert_eq!(json["provider_id"], "prov-1");
        assert_eq!(json["url"], "https://www.parfumerie.com.ar/fragancias");
        assert_eq!(json["scraped_at"], "1970-01-02 10:17:36.000Z");
        assert_eq!(json["status"], "success");
        assert_eq!(
            json["capture_path"],
            "captures/www.parfumerie.com.ar/capture-123456.json"
        );
        assert_eq!(json["product_count"], 2);
        assert_eq!(json["container_class"], "products");
    }
}
