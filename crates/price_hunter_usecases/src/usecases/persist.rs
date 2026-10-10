//! Use case: pure persistence decisions for scraped products (currency,
//! size, price-change and image diffs). All HTTP stays in infrastructure.
//!
//! Single responsibility: this module is now a thin re-export over
//! [`price_hunter_matching::persist`] so both the application and the store
//! adapter share one implementation with the dependency pointing inward.

pub use price_hunter_matching::persist::{
    fold_latest_prices, missing_images, price_unchanged, product_size, resolve_currency,
    stale_images,
};
