//! Auto-scrape browser lifecycle: single-instance guard plus launch/quit.
//!
//! One reason to change: how the scrape browser is acquired and released.
//! Driving the listing page lives in [`super::drive`].

use anyhow::Context;

use price_hunter_browser as browser;
use price_hunter_browser::instance::InstanceGuard;
use price_hunter_plan::AutoScrapeOptions;

use super::drive::drive_scrape;
use crate::infra::connect;

/// Automatically scrapes a listing page to completion: drives the site-specific
/// [`AutoScraper`](price_hunter_scraper::strategies::AutoScraper) strategy
/// (scroll+click, infinite scroll, or `page=N`) until the detected product
/// count stops increasing, then persists the largest grid to a JSON file and
/// to PocketBase. Runs headless or visible per `options`.
pub async fn auto_scrape(options: &AutoScrapeOptions) -> anyhow::Result<()> {
    if options.url.is_empty() {
        anyhow::bail!("-auto-scrape requires a URL argument");
    }
    let (store, _pb) = connect()?;
    let _instance = InstanceGuard::acquire().context("cannot take single-instance lock")?;
    let driver = browser::launch_with(options.headless).await?;
    let result = drive_scrape(&driver, options, &store).await;
    let quit = driver.quit().await;
    result?;
    quit.map_err(Into::into)
}
