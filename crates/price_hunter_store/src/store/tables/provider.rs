//! `provider_products` collection shapes (scraped listings + links).

#![deny(missing_docs)]

use serde::Serialize;

/// Payload for the `provider_products` collection.
#[derive(Serialize, Clone)]
pub(crate) struct ProviderProductPayload {
    /// Owning provider id.
    pub(crate) provider_id: String,
    /// Provider product URL.
    pub(crate) provider_product_url: String,
    /// Scraped name.
    pub(crate) name: String,
    /// Scraped brand text.
    pub(crate) brand_name: String,
    /// Normalized size.
    pub(crate) size: String,
    /// Last-seen timestamp.
    pub(crate) last_seen_at: String,
}

/// Payload for updating `provider_products.product_id`. A `None` value
/// serializes as `null`, clearing the relation.
#[derive(Serialize, Clone)]
pub(crate) struct ProductLinkPayload {
    /// Canonical product id or `None` to clear.
    pub(crate) product_id: Option<String>,
}

/// Payload for updating `provider_products.brand_id`. A `None` value
/// serializes as `null`, clearing the brand assignment.
#[derive(Serialize, Clone)]
pub(crate) struct BrandLinkPayload {
    /// Brand id or `None` to clear.
    pub(crate) brand_id: Option<String>,
}

#[cfg(test)]
#[allow(clippy::cognitive_complexity)]
mod tests {
    use super::*;
    use price_hunter_model::iso8601;

    #[test]
    fn provider_product_payload_serializes_relation_and_key() {
        let payload = ProviderProductPayload {
            provider_id: "prov-1".to_string(),
            provider_product_url: "/a/light-blue-homme-edp-50".to_string(),
            name: String::new(),
            brand_name: "dove".to_string(),
            size: "50 ml".to_string(),
            last_seen_at: iso8601(123456),
        };
        let json = serde_json::to_value(&payload).unwrap();
        assert_eq!(json["provider_id"], "prov-1");
        assert_eq!(json["provider_product_url"], "/a/light-blue-homme-edp-50");
        assert_eq!(json["name"], "");
        assert_eq!(json["brand_name"], "dove");
        assert_eq!(json["size"], "50 ml");
        assert_eq!(json["last_seen_at"], "1970-01-02 10:17:36.000Z");
    }

    #[test]
    fn product_link_payload_serializes_some_as_id_and_none_as_null() {
        let linked = serde_json::to_value(ProductLinkPayload {
            product_id: Some("prod-1".to_string()),
        })
        .unwrap();
        assert_eq!(linked["product_id"], "prod-1");

        let cleared = serde_json::to_value(ProductLinkPayload { product_id: None }).unwrap();
        assert_eq!(cleared["product_id"], serde_json::Value::Null);
    }
}
