//! Minimal driver abstraction so `WindowedAutoScraper` can be tested offline
//! with a fake driver that serves synthetic HTML and records `goto` calls.
//! Only compiled for tests to avoid `async_trait` double-boxing in production
//! (see 3f35cac regression — `DriverPage` added generic `try_reload` boxed
//! futures + `Windowed` unconditional wrapping → stack overflow on 5M pages).
//!
//! One reason to change: what a page driver looks like in tests.

#[cfg(test)]
use anyhow::Result;
#[cfg(test)]
use thirtyfour::prelude::*;

#[cfg(test)]
use async_trait::async_trait;

/// Minimal driver abstraction so `WindowedAutoScraper` can be tested offline
/// with a fake driver that serves synthetic HTML and records `goto` calls.
#[cfg(test)]
#[async_trait]
pub(crate) trait DriverPage: Send + Sync {
    /// The current page URL.
    async fn current_url(&self) -> Result<String>;
    /// The current page HTML source.
    async fn source(&self) -> Result<String>;
    /// Navigates to `url`.
    async fn goto(&self, url: &str) -> Result<()>;
}

#[cfg(test)]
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
