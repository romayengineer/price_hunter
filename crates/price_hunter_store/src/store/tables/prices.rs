//! `provider_product_prices` table shapes.

#![deny(missing_docs)]

use serde::{Deserialize, Serialize};

/// A `provider_product_prices` row used to resolve the latest price per
/// provider product (list sorted by `-created`, keep first occurrence).
#[derive(Default, Deserialize, Debug)]
#[allow(dead_code)]
pub(crate) struct ProviderPriceRow {
    /// Record id.
    pub(crate) id: String,
    /// Owning provider product id.
    pub(crate) provider_product_id: String,
    /// Price value.
    pub(crate) price: f64,
}

/// Row shape of a price record.
#[derive(Default, Deserialize, Debug)]
#[allow(dead_code)]
pub(crate) struct PriceRow {
    /// Record id.
    pub(crate) id: String,
    /// Price value.
    pub(crate) price: f64,
    /// Currency code.
    pub(crate) currency: String,
}

/// Payload for the `provider_product_prices` collection.
#[derive(Serialize, Clone)]
pub(crate) struct ProviderPricePayload {
    /// Owning provider product id.
    pub(crate) provider_product_id: String,
    /// Owning scrape id.
    pub(crate) scrape_id: String,
    /// Price value.
    pub(crate) price: f64,
    /// Currency code.
    pub(crate) currency: String,
    /// Original price text.
    pub(crate) price_text: String,
}

#[cfg(test)]
#[allow(clippy::cognitive_complexity)]
mod tests {
    use super::*;

    #[test]
    fn price_payload_serializes_relation_and_values() {
        let payload = ProviderPricePayload {
            provider_product_id: "pp-1".to_string(),
            scrape_id: "scr-1".to_string(),
            price: 242100.0,
            currency: "ARS".to_string(),
            price_text: "242.100".to_string(),
        };
        let json = serde_json::to_value(&payload).unwrap();
        assert_eq!(json["provider_product_id"], "pp-1");
        assert_eq!(json["scrape_id"], "scr-1");
        assert_eq!(json["price"], 242100.0);
        assert_eq!(json["currency"], "ARS");
        assert_eq!(json["price_text"], "242.100");
    }
}
