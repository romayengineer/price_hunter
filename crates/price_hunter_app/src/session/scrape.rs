//! Auto-scrape session: drives a listing page to completion, persisting each
//! batch of newly detected products to a JSON file and to PocketBase as the
//! scrape progresses.

use anyhow::Context;
use thirtyfour::prelude::*;

use price_hunter_browser as browser;
use price_hunter_browser::instance::InstanceGuard;
use price_hunter_capture as capture;
use price_hunter_core::domain::detect::{Detection, Product};
use price_hunter_domain::scrape::AutoScrapeOptions;
use price_hunter_scraper as autoscrape;
use price_hunter_store::Store;

use crate::connect;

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
        price_hunter_domain::scrape::strategy_kind_name(price_hunter_domain::scrape::effective_strategy(url, options))
    );

    let mut seen: std::collections::HashSet<String> = std::collections::HashSet::new();
    let detection = autoscrape::scrape_until_no_growth_with_store(
        driver,
        strategy.as_mut(),
        price_hunter_domain::scrape::SETTLE,
        price_hunter_domain::scrape::MAX_STEPS,
        Some(store),
        |detection| {
            let new_products = price_hunter_domain::model::product_delta(&detection.products, &mut seen);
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
        let new_products = price_hunter_domain::model::product_delta(&detection.products, &mut seen);
        if !new_products.is_empty() {
            persist_new_products(store, url, &new_products);
        }
    }
    println!("Scraped {} products from {url}", price_hunter_domain::capture::count_of(&detection));
    Ok(price_hunter_domain::capture::count_of(&detection))
}

/// Writes a JSON capture for only the delta products and persists them to
/// PocketBase (delta only, `product_count = delta.len()`). A failed
/// write/save is logged, never fatal — the scrape continues. In-memory only,
/// so restarts re-emit all products as new.
fn persist_new_products(store: &Store, url: &str, new_products: &[Product]) {
    if new_products.is_empty() {
        return;
    }
    log::info!("new products {}", new_products.len());
    let detection = price_hunter_domain::capture::build_delta_detection(new_products);
    let Some(path) = write_capture_or_log(url, &detection) else {
        return;
    };
    persist_delta_or_log(store, url, &path, new_products);
}

fn write_capture_or_log(url: &str, detection: &Detection) -> Option<std::path::PathBuf> {
    match capture::write_capture("captures", url, detection) {
        Ok(path) => Some(path),
        Err(e) => {
            log::error!("Could not write capture for {url}: {e}");
            None
        }
    }
}

fn persist_delta_or_log(
    store: &Store,
    url: &str,
    path: &std::path::Path,
    new_products: &[Product],
) {
    let now = price_hunter_domain::time::now_secs();
    match store.save_incremental(
        url,
        now,
        &path.display().to_string(),
        new_products.len(),
        new_products,
    ) {
        Ok(()) => println!(
            "Persisted {} new products to {}",
            new_products.len(),
            path.display()
        ),
        Err(e) => log::error!("Could not persist capture to the store: {e}"),
    }
}
