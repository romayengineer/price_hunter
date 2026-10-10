//! Settle step: polls the product count until a load-more batch lands.
//!
//! One reason to change: how long the loop waits for products to load.

use std::time::Duration;

use anyhow::Result;
use thirtyfour::prelude::*;

use price_hunter_plan::POLL_INTERVAL;

use super::detect::detect_products;
use super::state::ScrapeState;

/// Polls the product count until it exceeds `before` (the count from before a
/// load-more action) or `timeout` elapses, updating `state.best` and firing
/// `on_growth` whenever the count grows. Returns the current best count.
pub(crate) async fn wait_for_growth(
    driver: &WebDriver,
    state: &mut ScrapeState<'_>,
    before: usize,
    timeout: Duration,
) -> Result<usize> {
    let deadline = tokio::time::Instant::now() + timeout;
    loop {
        let count = detect_products(driver, state).await?;
        if count > before {
            log::info!("product count grew from {before} to {count}");
            return Ok(count);
        }
        if tokio::time::Instant::now() >= deadline {
            log::info!(
                "waited {timeout:?} for product count to grow from {before}, current = {count}"
            );
            return Ok(count);
        }
        tokio::time::sleep(POLL_INTERVAL).await;
    }
}
