//! Latest price per provider product.
//!
//! One reason to change: how the latest price is resolved.

use std::collections::HashMap;

use price_hunter_model::PriceStoreError;

/// Latest price per provider product.
pub trait PriceHistory {
    /// Resolves the latest price per provider product (first row seen when
    /// listing prices newest-first).
    fn latest_price_per_provider_product(&self) -> Result<HashMap<String, f64>, PriceStoreError>;
}
