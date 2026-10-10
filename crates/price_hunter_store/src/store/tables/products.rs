//! `products` + `provider_products` table shapes.

#![deny(missing_docs)]

use serde::{Deserialize, Serialize};

/// Payload for the `products` collection.
#[derive(Serialize, Clone)]
pub(crate) struct ProductImportPayload {
    /// Brand text.
    pub(crate) brand: String,
    /// Product name without brand.
    pub(crate) product_name: String,
    /// Full display name.
    pub(crate) name: String,
    /// Category text.
    pub(crate) category: String,
    /// Whether the product is active.
    pub(crate) active: bool,
}

/// Row shape of a `products` import response.
#[derive(Default, Deserialize, Debug)]
#[allow(dead_code)]
pub(crate) struct ProductImportRow {
    /// Record id.
    pub(crate) id: String,
}

/// Result of importing a single CSV row.
pub(crate) enum RowOutcome {
    /// Row was created.
    Created,
    /// Row was skipped (duplicate/header/empty).
    Skipped,
}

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

/// Payload for the `provider_product_images` collection.
#[derive(Serialize, Clone)]
pub(crate) struct ProductImagePayload {
    /// Owning provider product id.
    pub(crate) provider_product_id: String,
    /// Image URL.
    pub(crate) url: String,
    /// Position in the card gallery.
    pub(crate) position: usize,
    /// Whether this is the primary image.
    pub(crate) is_primary: bool,
}

/// Row shape of a `provider_product_images` record.
#[derive(Default, Deserialize, Debug)]
#[allow(dead_code)]
pub(crate) struct ProductImageRow {
    /// Record id.
    pub(crate) id: String,
    /// Image URL.
    pub(crate) url: String,
    /// Position in the card gallery.
    pub(crate) position: usize,
}

#[cfg(test)]
#[allow(clippy::cognitive_complexity)]
mod tests {
    use super::*;
    use price_hunter_domain::time::iso8601;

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
    fn product_import_payload_serializes_csv_columns_and_active() {
        let payload = ProductImportPayload {
            brand: "adolfo dominguez".to_string(),
            product_name: "adn neroli ecstasy".to_string(),
            name: "adolfo dominguez adn neroli ecstasy".to_string(),
            category: String::new(),
            active: true,
        };
        let json = serde_json::to_value(&payload).unwrap();
        assert_eq!(json["brand"], "adolfo dominguez");
        assert_eq!(json["product_name"], "adn neroli ecstasy");
        assert_eq!(json["name"], "adolfo dominguez adn neroli ecstasy");
        assert_eq!(json["category"], "");
        assert_eq!(json["active"], true);
    }

    #[test]
    fn product_image_payload_marks_first_as_primary() {
        let payload = ProductImagePayload {
            provider_product_id: "pp-1".to_string(),
            url: "https://cdn.example/img/1.jpg".to_string(),
            position: 0,
            is_primary: true,
        };
        let json = serde_json::to_value(&payload).unwrap();
        assert_eq!(json["provider_product_id"], "pp-1");
        assert_eq!(json["position"], 0);
        assert_eq!(json["is_primary"], true);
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
