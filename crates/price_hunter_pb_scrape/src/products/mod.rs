//! Per-product scrape persistence: row resolution, prices, images, listing.
//!
//! `save` owns the per-product orchestration, `lookup` the paginated lookup
//! set + indexes, `patch` the changed-field patches, `prices` the price
//! upsert policy, `images` the image sync.

mod images;
mod lookup;
mod patch;
mod prices;
mod save;

pub(crate) use images::ImageSyncer;
pub(crate) use prices::PriceWriter;
