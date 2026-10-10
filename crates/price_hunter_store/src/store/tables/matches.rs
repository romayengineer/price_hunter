//! `provider_product_matches` table shapes.

#![deny(missing_docs)]

use serde::{Deserialize, Serialize};

use price_hunter_domain::model::ProviderMatchRow;

/// Payload for the `provider_product_matches` collection.
#[derive(Serialize, Clone)]
pub(crate) struct ProviderMatchPayload {
    /// Owning provider product id.
    pub(crate) provider_product_id: String,
    /// Canonical product id.
    pub(crate) product_id: String,
    /// Match score.
    pub(crate) score: f64,
    /// Match status.
    pub(crate) status: String,
}

/// Page shape of a `provider_product_matches` list response.
#[derive(Deserialize)]
pub(crate) struct MatchListResponse {
    /// Match rows.
    pub(crate) items: Vec<ProviderMatchRow>,
}

#[cfg(test)]
#[allow(clippy::cognitive_complexity)]
mod tests {
    use super::*;

    #[test]
    fn match_payload_serializes_relations_score_and_status() {
        let payload = ProviderMatchPayload {
            provider_product_id: "pp-1".to_string(),
            product_id: "prod-1".to_string(),
            score: 0.87,
            status: "confirmed".to_string(),
        };
        let json = serde_json::to_value(&payload).unwrap();
        assert_eq!(json["provider_product_id"], "pp-1");
        assert_eq!(json["product_id"], "prod-1");
        assert_eq!(json["score"], 0.87);
        assert_eq!(json["status"], "confirmed");
    }
}
