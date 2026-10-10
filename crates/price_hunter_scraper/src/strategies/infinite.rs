//! Infinite-scroll strategy.

use anyhow::Result;
use async_trait::async_trait;
use thirtyfour::prelude::*;

use super::AutoScraper;

/// Scrolls the page to the bottom on every call, letting infinite scroll load
/// more products without any button. The shared loop's count-based termination
/// decides when the listing is exhausted.
#[derive(Debug, Default)]
pub struct InfiniteScroll;

#[async_trait]
impl AutoScraper for InfiniteScroll {
    async fn next(&mut self, driver: &WebDriver) -> Result<bool> {
        let _ = driver
            .execute(
                "window.scrollTo(0, document.body.scrollHeight)",
                Vec::<serde_json::Value>::new(),
            )
            .await?;
        Ok(true)
    }
}
