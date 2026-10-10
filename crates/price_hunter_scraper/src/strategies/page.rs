//! `?page=N` navigation strategy.

use anyhow::Result;
use async_trait::async_trait;
use thirtyfour::prelude::*;

use price_hunter_core::domain::detect;

use super::AutoScraper;

/// Navigates `?page=N` for increasing N, starting at page 2 (the caller already
/// loaded page 1). Reports exhaustion when a page has no product grid.
#[derive(Debug)]
pub struct PageParam {
    base_url: String,
    param: String,
    page: u32,
}

impl PageParam {
    /// A pagination strategy that visits `base_url?param=N` for N = 2, 3, ...
    pub fn new(base_url: String, param: String) -> Self {
        Self {
            base_url,
            param,
            page: 1,
        }
    }
}

#[async_trait]
impl AutoScraper for PageParam {
    async fn next(&mut self, driver: &WebDriver) -> Result<bool> {
        self.page += 1;
        let url = price_hunter_domain::net::page_url(&self.base_url, &self.param, self.page);
        log::info!("page strategy: navigating to page {} ({url})", self.page);
        driver.goto(&url).await?;
        let source = driver.source().await?;
        let has_grid = detect::detect_grid(&source).is_some();
        if !has_grid {
            log::info!("page strategy: page {} has no grid, stopping", self.page);
        }
        Ok(has_grid)
    }
}
