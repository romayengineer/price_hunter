//! Strategies for revealing more products on a listing page.

use anyhow::Result;
use async_trait::async_trait;
use thirtyfour::prelude::*;

pub mod infinite;
pub mod page;
pub mod scroll_click;
pub mod windowed;

pub use infinite::InfiniteScroll;
pub use page::PageParam;
pub use scroll_click::ScrollAndClick;
pub use windowed::WindowedAutoScraper;

/// A strategy for automatically revealing more products on a listing page.
#[async_trait]
pub trait AutoScraper: Send + Sync {
    /// Advances the listing by one step (scroll+click, scroll, or page=N
    /// navigation). Returns `Ok(true)` if a subsequent call may reveal more
    /// products, `Ok(false)` when the strategy is exhausted (e.g. the load-more
    /// button is gone or the next page has no grid).
    async fn next(&mut self, driver: &WebDriver) -> Result<bool>;
}
