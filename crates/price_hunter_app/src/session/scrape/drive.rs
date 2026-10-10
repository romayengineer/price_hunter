//! Auto-scrape driving: navigation, strategy selection and growth callbacks.
//!
//! One reason to change: how the listing page is driven to completion.
//! Browser lifecycle lives in [`super::lifecycle`]; capture persistence in
//! [`super::super::sink`].

use anyhow::Context;
use thirtyfour::prelude::*;

use price_hunter_plan::AutoScrapeOptions;
use price_hunter_scraper as autoscrape;
use price_hunter_store::Store;

use super::super::sink::persist_new_products;

/// Runs the auto-scrape loop on an already-launched `driver`, persisting each
/// batch of newly detected products as the scrape progresses. Returns the
/// number of products scraped.
pub(super) async fn drive_scrape(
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
