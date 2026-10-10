//! Stored (provider product, canonical product) comparisons.

use serde::Deserialize;

/// One stored (provider product, canonical product) comparison.
#[derive(Default, Deserialize, Debug)]
pub struct ProviderMatchRow {
    /// The record id.
    pub id: String,
    /// The provider product id.
    pub provider_product_id: String,
    /// The canonical product id.
    pub product_id: String,
    /// The similarity score (0.0–1.0).
    pub score: f64,
    /// The match status (`pending`/`confirmed`).
    pub status: String,
}

/// Outcome of writing one comparison row.
#[derive(Debug, PartialEq, Eq)]
pub enum MatchInsert {
    /// The row was created.
    Created,
    /// The pair already exists (unique index) — e.g. inserted by a concurrent
    /// run — so it counts as already computed.
    AlreadyExists,
}
