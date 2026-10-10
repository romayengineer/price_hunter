//! Interactive sessions: browse polling and auto-scrape driving.

pub mod browse;
pub mod scrape;
pub(crate) mod sink;

pub use browse::browse;
pub use scrape::auto_scrape;
