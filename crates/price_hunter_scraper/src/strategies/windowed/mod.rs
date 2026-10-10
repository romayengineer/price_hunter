//! Windowing wrapper that reloads `?page=N` once the DOM grows too large.
//!
//! One reason to change: how the windowing decorator is shaped. Reload policy
//! lives in [`policy`], reload mechanics in [`reloader`].

use std::collections::HashSet;

use anyhow::Result;
use async_trait::async_trait;
use thirtyfour::prelude::*;

use price_hunter_plan::POLL_INTERVAL;

use crate::driver::DriverPage;

use super::AutoScraper;

mod policy;
mod reloader;

/// Wraps another [`AutoScraper`] and reloads the same `?page=N` when the
/// detected product count reaches `threshold`. This drops earlier products from
/// the DOM (they remain in the caller's `seen` set via incremental saves) so
/// the page stays responsive on large listings. Only active when the current
/// URL contains `param`.
pub struct WindowedAutoScraper {
    inner: Box<dyn AutoScraper>,
    param: String,
    threshold: usize,
    pub(crate) reloaded: HashSet<u32>,
}

impl WindowedAutoScraper {
    /// Wraps `inner` with windowing for `param` at `threshold`.
    pub fn new(inner: Box<dyn AutoScraper>, param: String, threshold: usize) -> Self {
        Self {
            inner,
            param,
            threshold,
            reloaded: HashSet::new(),
        }
    }
}

#[async_trait]
impl AutoScraper for WindowedAutoScraper {
    async fn next(&mut self, driver: &WebDriver) -> Result<bool> {
        // Pre-click check: if DOM already large before advancing, reload immediately.
        if self.try_reload_if_needed(driver).await? {
            return Ok(true);
        }
        let progressed = self.inner.next(driver).await?;
        if !progressed {
            return Ok(false);
        }
        // Post-growth check: immediately after the site action (live DOM total),
        // so a batch that crosses 120 (e.g. 108 -> 126) triggers reload in the same step
        // instead of one batch later. Brief sleep lets the page settle before peeking.
        tokio::time::sleep(POLL_INTERVAL).await;
        if self.try_reload_if_needed(driver).await? {
            return Ok(true);
        }
        Ok(true)
    }
}

impl WindowedAutoScraper {
    /// Reloads the current page when the live-DOM total reaches the threshold.
    /// Generic over [`DriverPage`] so tests can drive it with a fake; the
    /// [`AutoScraper`] impl passes the real [`WebDriver`].
    pub(crate) async fn try_reload_if_needed<D: DriverPage>(
        &mut self,
        driver: &D,
    ) -> Result<bool> {
        reloader::try_reload_if_needed(driver, &self.param, self.threshold, &mut self.reloaded)
            .await
    }
}
