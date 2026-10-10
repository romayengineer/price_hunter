//! Shared drive loop: builds strategies and scrapes until no growth.
//!
//! Split by responsibility: [`factory`] picks the strategy for a URL,
//! [`run`] drives it to exhaustion, [`page`] holds the test-only
//! driver abstraction.

pub mod factory;
pub mod page;
pub mod run;

#[cfg(test)]
pub(crate) use page::DriverPage;

pub use factory::strategy_for;
pub use run::{scrape_until_no_growth, scrape_until_no_growth_with_store};
