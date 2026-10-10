//! Minimal driver abstraction so `WindowedAutoScraper` can be tested offline
//! with a fake driver that serves synthetic HTML and records `goto` calls.
//!
//! One reason to change: what a page driver looks like.
//!
//! Compiled unconditionally (not just for tests) so the windowing strategy
//! shares one generic `try_reload`/`peek_count` implementation for both the
//! real [`WebDriver`] and test fakes. Strategy wrapping stays conditional in
//! `factory` (see `needs_window`), so this does not reintroduce the 3f35cac
//! regression (generic `try_reload` boxed futures + unconditional wrapping →
//! stack overflow on 5M pages).

use anyhow::Result;
use thirtyfour::prelude::*;

use async_trait::async_trait;

/// Minimal driver abstraction so `WindowedAutoScraper` can be tested offline
/// with a fake driver that serves synthetic HTML and records `goto` calls.
#[async_trait]
pub(crate) trait DriverPage: Send + Sync {
    /// The current page URL.
    async fn current_url(&self) -> Result<String>;
    /// The current page HTML source.
    async fn source(&self) -> Result<String>;
    /// Navigates to `url`.
    async fn goto(&self, url: &str) -> Result<()>;
}

#[async_trait]
impl DriverPage for WebDriver {
    async fn current_url(&self) -> Result<String> {
        Ok(self.current_url().await?.to_string())
    }
    async fn source(&self) -> Result<String> {
        Ok(self.source().await?)
    }
    async fn goto(&self, url: &str) -> Result<()> {
        Ok(self.goto(url).await?)
    }
}
