//! Catalog of canonical products.
//!
//! One reason to change: what the application can read/write about
//! canonical `products`.

use price_hunter_model::{PriceStoreError, ProductInsert, ProductRow};

/// Catalog of canonical products.
pub trait ProductCatalog {
    /// Lists every canonical product with `active = true`.
    fn list_products(&self) -> Result<Vec<ProductRow>, PriceStoreError>;

    /// Lists every canonical product (no `active` filter — the matrix includes
    /// retired products that still have listings).
    fn list_all_products(&self) -> Result<Vec<ProductRow>, PriceStoreError>;

    /// Inserts one canonical product, reporting `AlreadyExists` when a product
    /// with the same `(brand, product_name)` is already present.
    fn create_product(
        &self,
        brand: &str,
        product_name: &str,
        name: &str,
    ) -> Result<ProductInsert, PriceStoreError>;

    /// Deletes one canonical product after unlinking any `provider_products`
    /// that reference it and cascade-deleting its `provider_product_matches`
    /// rows. Provider products are kept unlinked for future re-matching.
    fn delete_product(&self, product_id: &str) -> Result<(), PriceStoreError>;
}
