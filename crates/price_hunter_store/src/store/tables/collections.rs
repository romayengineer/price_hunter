//! PocketBase collection names (single source of truth).

#![deny(missing_docs)]

/// Canonical products collection.
pub(crate) const PRODUCTS_COLLECTION: &str = "products";
/// Brand collection.
pub(crate) const BRANDS_COLLECTION: &str = "brand";
/// Providers collection.
pub(crate) const PROVIDERS_COLLECTION: &str = "providers";
/// Scrapes collection.
pub(crate) const SCRAPES_COLLECTION: &str = "scrapes";
/// Provider products collection.
pub(crate) const PROVIDER_PRODUCTS_COLLECTION: &str = "provider_products";
/// Product images collection.
pub(crate) const PROVIDER_PRODUCT_IMAGES_COLLECTION: &str = "provider_product_images";
/// Match comparisons collection.
pub(crate) const PROVIDER_PRODUCT_MATCHES_COLLECTION: &str = "provider_product_matches";
/// Price history collection.
pub(crate) const PROVIDER_PRODUCT_PRICES_COLLECTION: &str = "provider_product_prices";
