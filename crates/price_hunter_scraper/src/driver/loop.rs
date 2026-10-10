//! Drive-loop control: runs the load-more loop to exhaustion.
//!
//! One reason to change: how the load-more loop terminates and reports growth.

use std::time::Duration;

use anyhow::Result;
use thirtyfour::prelude::*;

use price_hunter_detect::detect::Detection;
use price_hunter_plan::{NO_GROWTH_LIMIT, NoGrowthTracker};

use price_hunter_usecases::ports::DetectCatalog;

use crate::strategies::AutoScraper;

use super::detect::detect_products;
use super::state::ScrapeState;
use super::wait::wait_for_growth;

/// Drives `strategy` over the page `driver` currently shows, repeating the
/// load-more action until the detected product count stops increasing, the
/// strategy reports exhaustion, or the step budget is spent. `on_growth` is
/// invoked with the current (largest) detection whenever the detected product
/// count grows, so callers can persist incrementally instead of waiting for the
/// loop to finish. Returns the largest grid detected (or `None` if no grid was
/// ever found).
///
/// After each load-more action the loop waits (polling every [`POLL_INTERVAL`],
/// up to `load_timeout`) for the product count to actually grow, so one action
/// fully loads its batch before the next is issued instead of re-clicking while
/// the page is still loading.
///
/// [`POLL_INTERVAL`]: price_hunter_plan::POLL_INTERVAL
pub async fn scrape_until_no_growth(
    driver: &WebDriver,
    strategy: &mut dyn AutoScraper,
    load_timeout: Duration,
    max_steps: usize,
    on_growth: impl FnMut(&Detection),
) -> Result<Option<Detection>> {
    scrape_with_catalog(driver, strategy, load_timeout, max_steps, None, on_growth).await
}

/// Catalog-aware variant: reloads the brand/product catalog on every poll
/// (every `detect` call) so juleriaque and other stores with learned trusted
/// paths and `brand_from_name` benefit even when the brand table grows during
/// the scrape. Pass `Some(store)` from the app; tests pass `None`.
pub async fn scrape_until_no_growth_with_store<C: DetectCatalog>(
    driver: &WebDriver,
    strategy: &mut dyn AutoScraper,
    load_timeout: Duration,
    max_steps: usize,
    store: Option<&C>,
    on_growth: impl FnMut(&Detection),
) -> Result<Option<Detection>> {
    scrape_with_catalog(
        driver,
        strategy,
        load_timeout,
        max_steps,
        store.map(|s| s as &dyn DetectCatalog),
        on_growth,
    )
    .await
}

async fn scrape_with_catalog(
    driver: &WebDriver,
    strategy: &mut dyn AutoScraper,
    load_timeout: Duration,
    max_steps: usize,
    store: Option<&dyn DetectCatalog>,
    on_growth: impl FnMut(&Detection),
) -> Result<Option<Detection>> {
    let mut state = ScrapeState::new(NoGrowthTracker::new(NO_GROWTH_LIMIT), on_growth, store);

    state.last_count = detect_products(driver, &mut state).await?;
    log::info!(
        "auto-scrape initial: best = {} products (load_timeout={load_timeout:?}, max_steps={max_steps})",
        state.last_count
    );

    run_loop(driver, strategy, &mut state, load_timeout, max_steps).await?;
    Ok(state.best)
}

/// Runs the load-more loop until the strategy is exhausted, the no-growth
/// limit is reached, or `max_steps` is spent.
async fn run_loop(
    driver: &WebDriver,
    strategy: &mut dyn AutoScraper,
    state: &mut ScrapeState<'_>,
    load_timeout: Duration,
    max_steps: usize,
) -> Result<()> {
    for step in 0..max_steps {
        if !auto_scrape_iteration(driver, strategy, state, load_timeout, step).await? {
            return Ok(());
        }
    }
    log::info!("auto-scrape reached max_steps={max_steps}, stopping");
    Ok(())
}

/// One iteration of the auto-scrape loop: advances the strategy (one load-more
/// action), waits for its products to load, and records the step in the
/// no-growth tracker. Returns `false` when the loop should stop.
#[allow(clippy::cognitive_complexity)]
async fn auto_scrape_iteration(
    driver: &WebDriver,
    strategy: &mut dyn AutoScraper,
    state: &mut ScrapeState<'_>,
    load_timeout: Duration,
    step: usize,
) -> Result<bool> {
    if !strategy.next(driver).await? {
        log::info!("auto-scrape step {step}: strategy exhausted");
        return Ok(false);
    }
    let count = wait_for_growth(driver, state, state.last_count, load_timeout).await?;
    state.last_count = count;
    let keep_going = state.tracker.record(count);
    if !keep_going {
        log::info!(
            "auto-scrape step {step}: no growth for {} rounds, stopping (best = {count} products)",
            state.tracker.rounds()
        );
    } else {
        log::info!("auto-scrape step {step}: best = {count} products");
    }
    Ok(keep_going)
}
