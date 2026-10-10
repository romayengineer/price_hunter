//! Per-product scrape persistence: row resolution, prices, images, listing.
//!
//! The public entry point keeps its name/signature: [`Store::save_products`]
//! (in `resolve`). `PriceWriter` (in `prices`) owns the price upsert policy
//! and `ImageSyncer` (in `images`) owns image sync; `list` owns the paginated
//! lookup set.

mod images;
mod list;
mod prices;
mod resolve;

// SRP surface: helpers have no in-crate consumer outside their defining
// module yet, so the re-exports read as unused until callers adopt them.
#[allow(unused_imports)]
pub(crate) use images::ImageSyncer;
#[allow(unused_imports)]
pub(crate) use prices::PriceWriter;
