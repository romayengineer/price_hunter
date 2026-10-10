//! Catalog of providers and their scraped products.
//!
//! One reason to change: what the application can read/write about
//! providers and `provider_products`.

use price_hunter_model::{PriceStoreError, ProviderProductRow, ProviderRow};

/// Catalog of providers and their scraped products.
pub trait ProviderCatalog {
    /// Lists every provider.
    fn list_providers(&self) -> Result<Vec<ProviderRow>, PriceStoreError>;

    /// Lists every provider product.
    fn list_provider_products(&self) -> Result<Vec<ProviderProductRow>, PriceStoreError>;

    /// Writes `brand_id` on a provider product.
    fn update_brand_link(
        &self,
        provider_product_id: &str,
        brand_id: Option<&str>,
    ) -> Result<(), PriceStoreError>;

    /// Deletes a provider product and its related rows (prices, images and
    /// match candidates) so nothing orphaned is left behind.
    fn delete_provider_product(&self, provider_product_id: &str) -> Result<(), PriceStoreError>;
}
