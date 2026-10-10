//! Detection fallback chain for the browse session: brand-aware grid
//! detection first, then product-aware, then generic.

use price_hunter_detect::detect::{self, Detection};
use price_hunter_store::Store;
use price_hunter_usecases::ports::{BrandCatalog, ProductCatalog};

#[allow(clippy::cognitive_complexity)]
pub(crate) fn detect_grid_best(source: &str, store: &Store) -> Option<Detection> {
    if let Ok(brands) = store.list_brands()
        && !brands.is_empty()
        && let Some(d) = detect::detect_grid_with_brands(
            source,
            &brands.into_iter().map(|b| b.name).collect::<Vec<_>>(),
        )
    {
        return Some(d);
    }
    if let Ok(products) = store.list_products()
        && !products.is_empty()
        && let Some(d) = detect::detect_grid_with_products(source, &products)
    {
        return Some(d);
    }
    detect::detect_grid(source)
}
