//! Product × provider price matrix served by `GET /matrix`.

use std::collections::HashMap;

use serde::Serialize;

/// One provider column in the product × provider matrix.
#[derive(Serialize)]
pub struct MatrixProvider {
    /// The provider record id.
    pub id: String,
    /// The provider's hostname.
    pub domain: String,
    /// The provider's display name.
    pub name: String,
}

/// One product row in the matrix: the full display name (brand, product_name
/// and size joined) plus the latest price per provider id. Providers that
/// don't carry the product are simply absent from `prices`. Rows are per
/// `(product_id, size)` so the same product can appear multiple times for
/// different sizes.
#[derive(Serialize)]
pub struct MatrixRow {
    /// The canonical product id.
    pub product_id: String,
    /// The normalized size for this row (empty when unknown).
    pub size: String,
    /// The full display name (brand + product_name + size when present).
    pub name: String,
    /// The latest price per provider id.
    pub prices: HashMap<String, f64>,
}

/// The product × provider price matrix served by `GET /matrix`. Every row has
/// prices at two or more providers (no single-provider rows); columns include
/// every provider.
#[derive(Serialize)]
pub struct Matrix {
    /// When the matrix was built (ISO-8601, UTC).
    pub generated_at: String,
    /// One column per provider.
    pub providers: Vec<MatrixProvider>,
    /// One row per product priced at two or more providers.
    pub rows: Vec<MatrixRow>,
}
