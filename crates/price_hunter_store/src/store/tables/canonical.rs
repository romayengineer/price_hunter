//! `products` collection shapes (canonical catalog rows).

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

#[cfg(test)]
#[allow(clippy::cognitive_complexity)]
mod tests {
    use super::*;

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
}
