//! Thin composer over the drive loop.
//!
//! One reason to change: what the `run` import path re-exports. Loop control
//! lives in [`loop`], detection in [`detect`], settling in [`wait`], and loop
//! state in [`state`].
//!
//! [`loop`]: super::r#loop
//! [`detect`]: super::detect
//! [`wait`]: super::wait
//! [`state`]: super::state

pub use super::r#loop::{scrape_until_no_growth, scrape_until_no_growth_with_store};
