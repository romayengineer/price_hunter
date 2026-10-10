//! Canonical catalog records: products, brands and insert outcomes.

use serde::Deserialize;

/// A canonical product used by the fuzzy matcher. `name` already holds the
/// full display name (brand + product_name); `brand` is the canonical
/// brand (also used to assign a brand to linked provider products).
#[derive(Default, Deserialize, Debug)]
pub struct ProductRow {
    /// The record id.
    pub id: String,
    /// The full display name (brand + product_name).
    pub name: String,
    /// The canonical brand name.
    pub brand: String,
    /// The raw product name without brand and size.
    #[serde(default)]
    pub product_name: String,
}

/// A canonical brand.
#[derive(Default, Deserialize, Debug)]
pub struct BrandRow {
    /// The record id.
    pub id: String,
    /// The brand name.
    pub name: String,
}

/// Outcome of inserting one canonical product.
#[derive(Debug, PartialEq, Eq)]
pub enum ProductInsert {
    /// The product was created.
    Created,
    /// A product with the same `(brand, product_name)` already exists
    /// (unique index), so the insert was skipped.
    AlreadyExists,
}
