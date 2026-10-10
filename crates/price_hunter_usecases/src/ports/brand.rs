//! Catalog of brands.
//!
//! One reason to change: what the application can read about the `brand`
//! table.

use price_hunter_model::{BrandRow, PriceStoreError};

/// Catalog of brands.
pub trait BrandCatalog {
    /// Lists every brand (id + name).
    fn list_brands(&self) -> Result<Vec<BrandRow>, PriceStoreError>;
}
