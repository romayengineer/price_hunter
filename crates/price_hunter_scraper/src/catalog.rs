//! Catalog surface the scraper needs for brand/product-aware detection.

use price_hunter_domain::ports::{BrandCatalog, ProductCatalog};

/// Catalog surface the scraper needs for brand/product-aware detection.
/// Blanket-implemented so any store implementing both ports works.
pub trait DetectCatalog: BrandCatalog + ProductCatalog {}

impl<T: BrandCatalog + ProductCatalog> DetectCatalog for T {}
