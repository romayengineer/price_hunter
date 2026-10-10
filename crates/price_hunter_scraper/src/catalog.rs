//! Catalog surface the scraper needs for brand/product-aware detection.
//!
//! One reason to change: what catalog data the drive loop may consult.
//! Blanket-implemented so any store implementing both ports works. Lives here
//! (not in `usecases::ports`) so the scraper owns its dependency and the
//! application layer stays free of scraper concerns.

use price_hunter_usecases::ports::{BrandCatalog, ProductCatalog};

/// Catalog surface the scraper needs for brand/product-aware detection.
/// Blanket-implemented so any store implementing both ports works.
pub trait DetectCatalog: BrandCatalog + ProductCatalog {}

impl<T: BrandCatalog + ProductCatalog> DetectCatalog for T {}
