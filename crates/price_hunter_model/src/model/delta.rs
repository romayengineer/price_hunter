//! In-memory product delta helper.

use std::collections::HashSet;

use super::detection::Product;

/// Returns only the products not yet seen (inserting their `delta_key` into `seen`).
/// `seen` is in-memory only and tracks full product identity, not just name.
pub fn product_delta(products: &[Product], seen: &mut HashSet<String>) -> Vec<Product> {
    products
        .iter()
        .filter(|p| seen.insert(p.delta_key()))
        .cloned()
        .collect()
}
