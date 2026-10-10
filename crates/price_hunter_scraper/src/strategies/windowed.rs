//! Windowing wrapper that reloads `?page=N` once the DOM grows too large.

use std::collections::HashSet;
use std::sync::atomic::{AtomicBool, Ordering};

use anyhow::Result;
use async_trait::async_trait;
use thirtyfour::prelude::*;

use price_hunter_core::domain::detect;
use price_hunter_domain::net::{extract_page, set_page_url};
use price_hunter_domain::scrape::{
    POLL_INTERVAL, should_skip_window_reload, window_disabled,
};

#[cfg(test)]
use crate::driver::DriverPage;

use super::AutoScraper;

pub(crate) static WINDOW_RELOADED: AtomicBool = AtomicBool::new(false);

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
    #[cfg(not(test))]
    async fn try_reload_if_needed(&mut self, driver: &WebDriver) -> Result<bool> {
        let current_url = driver
            .current_url()
            .await
            .map(|u| u.to_string())
            .unwrap_or_default();
        if self.is_disabled_or_missing_param(&current_url) {
            return Ok(false);
        }
        let total = peek_count(driver).await?;
        let page = extract_page(&current_url, &self.param).unwrap_or(1);
        if self.should_skip_reload(total, page, &current_url) {
            return Ok(false);
        }
        self.do_reload(&current_url, page, total, driver).await
    }

    #[cfg(test)]
    pub(crate) async fn try_reload_if_needed<D: DriverPage>(
        &mut self,
        driver: &D,
    ) -> Result<bool> {
        let current_url = driver.current_url().await.unwrap_or_default();
        if self.is_disabled_or_missing_param(&current_url) {
            return Ok(false);
        }
        let total = peek_count(driver).await?;
        let page = extract_page(&current_url, &self.param).unwrap_or(1);
        if self.should_skip_reload(total, page, &current_url) {
            return Ok(false);
        }
        self.do_reload(&current_url, page, total, driver).await
    }

    fn is_disabled_or_missing_param(&self, url: &str) -> bool {
        window_disabled(self.threshold, url, &self.param)
    }

    fn should_skip_reload(&self, total: usize, page: u32, url: &str) -> bool {
        let already = self.reloaded.contains(&page);
        if should_skip_window_reload(total, self.threshold, already) {
            if already && total >= self.threshold {
                log::debug!(
                    "window: page {page} already reloaded, skipping same-url reload (total {total} >= {})",
                    self.threshold
                );
            } else {
                log::debug!(
                    "window: {total} products < threshold {}, continuing ({url})",
                    self.threshold
                );
            }
            return true;
        }
        false
    }

    #[cfg(not(test))]
    async fn do_reload(
        &mut self,
        current_url: &str,
        page: u32,
        total: usize,
        driver: &WebDriver,
    ) -> Result<bool> {
        self.reloaded.insert(page);
        let url = set_page_url(current_url, &self.param, page);
        log::info!(
            "memory optimization: reloading {url} (window threshold {} reached with {total} products)",
            self.threshold
        );
        WINDOW_RELOADED.store(true, Ordering::SeqCst);
        driver.goto(&url).await?;
        Ok(true)
    }

    #[cfg(test)]
    async fn do_reload<D: DriverPage>(
        &mut self,
        current_url: &str,
        page: u32,
        total: usize,
        driver: &D,
    ) -> Result<bool> {
        self.reloaded.insert(page);
        let url = set_page_url(current_url, &self.param, page);
        log::info!(
            "memory optimization: reloading {url} (window threshold {} reached with {total} products)",
            self.threshold
        );
        WINDOW_RELOADED.store(true, Ordering::SeqCst);
        driver.goto(&url).await?;
        Ok(true)
    }
}

#[cfg(not(test))]
async fn peek_count(driver: &WebDriver) -> Result<usize> {
    let url = driver
        .current_url()
        .await
        .map(|u| u.to_string())
        .unwrap_or_default();
    let source = driver.source().await?;
    let count = detect::detect_grid(&source)
        .map(|d| d.products.len())
        .unwrap_or(0);
    log::debug!("window peek: {count} products on {url}");
    Ok(count)
}

#[cfg(test)]
async fn peek_count<D: DriverPage>(driver: &D) -> Result<usize> {
    let url = driver.current_url().await.unwrap_or_default();
    let source = driver.source().await?;
    let count = detect::detect_grid(&source)
        .map(|d| d.products.len())
        .unwrap_or(0);
    log::debug!("window peek: {count} products on {url}");
    Ok(count)
}
