//! Auto-scrape session: drives a listing page to completion, persisting each
//! batch of newly detected products to a JSON file and to PocketBase as the
//! scrape progresses.
//!
//! One reason to change: how the drive loop is orchestrated (navigation,
//! strategy selection, growth callbacks). Browser lifecycle stays here;
//! capture persistence lives in [`super::sink`].

use anyhow::Context;
use thirtyfour::prelude::*;

use price_hunter_browser as browser;
use price_hunter_browser::instance::InstanceGuard;
use price_hunter_plan::AutoScrapeOptions;
use price_hunter_scraper as autoscrape;
use price_hunter_store::Store;

use super::sink::persist_new_products;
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
    let store = connect()?;
    let _instance = InstanceGuard::acquire().context("cannot take single-instance lock")?;
    let driver = browser::launch_with(options.headless).await?;
    let result = auto_scrape_with_driver(&driver, options, &store).await;
    let quit = driver.quit().await;
    result?;
    quit.map_err(Into::into)
}

/// Runs the auto-scrape loop on an already-launched `driver`, persisting each
/// batch of newly detected products as the scrape progresses. Returns the
/// number of products scraped.
async fn auto_scrape_with_driver(
    driver: &WebDriver,
    options: &AutoScrapeOptions,
    store: &Store,
) -> anyhow::Result<usize> {
    let url = &options.url;
    println!("Navigating to {url}");
    driver
        .goto(url)
        .await
        .with_context(|| format!("could not navigate to {url}"))?;

    let mut strategy = autoscrape::strategy_for(url, options);
    println!(
        "Auto-scraping {url} with {} strategy",
        price_hunter_plan::strategy_kind_name(price_hunter_plan::effective_strategy(url, options))
    );

    let mut seen: std::collections::HashSet<String> = std::collections::HashSet::new();
    let detection = autoscrape::scrape_until_no_growth_with_store(
        driver,
        strategy.as_mut(),
        price_hunter_plan::SETTLE,
        price_hunter_plan::MAX_STEPS,
        Some(store),
        |detection| {
            let new_products = price_hunter_model::product_delta(&detection.products, &mut seen);
            if new_products.is_empty() {
                return;
            }
            persist_new_products(store, url, &new_products);
        },
    )
    .await?;

    // Persist any products seen in the final detection that weren't saved by a
    // growth callback (e.g. strategy exhaustion before a growth).
    if let Some(detection) = &detection {
        let new_products = price_hunter_model::product_delta(&detection.products, &mut seen);
        if !new_products.is_empty() {
            persist_new_products(store, url, &new_products);
        }
    }
    println!("Scraped {} products from {url}", price_hunter_capture::count_of(&detection));
    Ok(price_hunter_capture::count_of(&detection))
}
