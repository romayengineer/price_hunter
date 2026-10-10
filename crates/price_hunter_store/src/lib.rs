//! Thin composition facade over the PocketBase sub-crates
//! (`price_hunter_pb_repo`, `price_hunter_pb_scrape`, `price_hunter_pb_import`).
//!
//! One reason to change: which sub-crate backs each [`Store`] entry point.

#![deny(missing_docs)]

pub mod store;

pub use store::Error;
pub use store::{PbImporter, PbRepo, PbScraper, Store};
