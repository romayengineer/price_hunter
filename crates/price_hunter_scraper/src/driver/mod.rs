//! Shared drive loop: builds strategies and scrapes until no growth.
//!
//! Split by responsibility: [`factory`] picks the strategy for a URL,
//! [`loop`](r#loop) drives it to exhaustion, [`detect`] detects the grid on
//! the live page, [`wait`] settles each batch, [`state`] holds the loop state
//! plus the window-reload signal, [`page`] holds the driver abstraction, and
//! [`run`] re-exports the public entry points.

pub mod detect;
pub mod factory;
pub mod page;
pub mod r#loop;
pub mod run;
pub mod state;
pub mod wait;

pub(crate) use page::DriverPage;

pub use factory::strategy_for;
pub use run::{scrape_until_no_growth, scrape_until_no_growth_with_store};
