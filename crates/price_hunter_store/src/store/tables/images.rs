//! `provider_product_images` collection shapes.

#![deny(missing_docs)]

use serde::{Deserialize, Serialize};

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
mod tests {
    use super::*;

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
}
