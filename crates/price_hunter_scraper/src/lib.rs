//! Site-specific automatic scraping: drives a browser to a listing page and
//! keeps revealing more products until the detected count stops growing.
//!
//! Sites differ in how they paginate — a "load more" button, infinite scroll,
//! or `?page=N` URLs. The [`AutoScraper`] trait abstracts one such mechanism
//! per site; the shared [`scrape_until_no_growth`] loop drives any strategy to
//! completion and returns the largest product grid seen.

pub mod catalog;
pub mod driver;
pub mod strategies;

#[cfg(test)]
#[allow(clippy::cognitive_complexity)]
#[allow(clippy::await_holding_lock)]
mod tests;

pub use catalog::DetectCatalog;
pub use driver::{scrape_until_no_growth, scrape_until_no_growth_with_store, strategy_for};
pub use strategies::{AutoScraper, InfiniteScroll, PageParam, ScrollAndClick, WindowedAutoScraper};
