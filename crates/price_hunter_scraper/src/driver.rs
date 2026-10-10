//! Shared drive loop: builds strategies and scrapes until no growth.

use std::sync::atomic::Ordering;
use std::time::Duration;

use anyhow::Result;
use thirtyfour::prelude::*;

#[cfg(test)]
use async_trait::async_trait;

use price_hunter_detect::detect::{self, Detection};
use price_hunter_domain::scrape::{
    AutoScrapeOptions, NO_GROWTH_LIMIT, NoGrowthTracker, POLL_INTERVAL, StrategyKind,
    effective_strategy, needs_window,
};

use price_hunter_domain::ports::DetectCatalog;
use crate::strategies::{
    AutoScraper, InfiniteScroll, PageParam, ScrollAndClick, WindowedAutoScraper,
};
use crate::strategies::windowed::WINDOW_RELOADED;

/// Minimal driver abstraction so `WindowedAutoScraper` can be tested offline
/// with a fake driver that serves synthetic HTML and records `goto` calls.
/// Only compiled for tests to avoid `async_trait` double-boxing in production
/// (see 3f35cac regression — `DriverPage` added generic `try_reload` boxed
/// futures + `Windowed` unconditional wrapping → stack overflow on 5M pages).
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

/// Builds the strategy for `url`, applying CLI overrides on top of the
/// host-specific default. Any strategy is wrapped with
/// [`WindowedAutoScraper`] when windowing is enabled (`window_threshold != 0`);
/// the wrapper itself checks `current_url` for `?page=N` (or custom
/// `-page-param`) at runtime, so the same page is reloaded once the product count
/// reaches `window_threshold`, dropping earlier products from the DOM.
pub fn strategy_for(url: &str, options: &AutoScrapeOptions) -> Box<dyn AutoScraper> {
    let kind = effective_strategy(url, options);
    let inner: Box<dyn AutoScraper> = match kind {
        StrategyKind::ScrollClick => Box::new(ScrollAndClick::new(options.button.clone())),
        StrategyKind::InfiniteScroll => Box::new(InfiniteScroll),
        StrategyKind::Page => Box::new(PageParam::new(
            url.to_string(),
            options.page_param_name().to_string(),
        )),
    };
    let threshold = options.window_threshold();
    let param = options.page_param_name();
    if needs_window(threshold) {
        Box::new(WindowedAutoScraper::new(
            inner,
            param.to_string(),
            threshold,
        ))
    } else {
        inner
    }
}

#[allow(clippy::cognitive_complexity)]
fn detect_best_with_store(source: &str, store: Option<&dyn DetectCatalog>) -> Option<Detection> {
    if let Some(s) = store
        && let Ok(brands) = s.list_brands()
        && !brands.is_empty()
        && let Some(d) =
            detect::detect_grid_with_brands(source, &brands.into_iter().map(|b| b.name).collect::<Vec<_>>())
    {
        return Some(d);
    }
    if let Some(s) = store
        && let Ok(products) = s.list_products()
        && !products.is_empty()
        && let Some(d) = detect::detect_grid_with_products(source, &products)
    {
        return Some(d);
    }
    detect::detect_grid(source)
}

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
    let mut state = ScrapeState {
        best: None,
        tracker: NoGrowthTracker::new(NO_GROWTH_LIMIT),
        last_count: 0,
        on_growth: Box::new(on_growth),
        store,
    };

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

/// Mutable state threaded through the auto-scrape loop.
struct ScrapeState<'a> {
    best: Option<Detection>,
    tracker: NoGrowthTracker,
    last_count: usize,
    on_growth: Box<dyn FnMut(&Detection) + 'a>,
    store: Option<&'a dyn DetectCatalog>,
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

/// Detects products on the current page, updating `state.best` with any larger
/// grid and invoking `on_growth` when the count grows. Returns the current best
/// product count. When a memory-optimization window reload just happened
/// (`WINDOW_RELOADED`), the new window's grid replaces `best` even when
/// smaller, and the no-growth tracker is reset so subsequent growth in the
/// new window is not treated as a stall.
#[allow(clippy::cognitive_complexity)]
async fn detect_products(driver: &WebDriver, state: &mut ScrapeState<'_>) -> Result<usize> {
    let url = driver
        .current_url()
        .await
        .map(|u| u.to_string())
        .unwrap_or_default();
    let source = driver.source().await?;
    let Some(detection) = detect_best_with_store(&source, state.store) else {
        log::info!("no product grid on {url}");
        if WINDOW_RELOADED.swap(false, Ordering::SeqCst) {
            log::info!("window reload: resetting best after navigation to {url}");
            state.best = None;
            state.tracker.reset();
            return Ok(0);
        }
        return Ok(price_hunter_domain::capture::count_of(&state.best));
    };
    let count = detection.products.len();
    let container = &detection.container;
    log::info!(
        "detected {count} products on {url} (container: {:?}, child_count: {})",
        container.classes,
        container.child_count
    );
    if WINDOW_RELOADED.swap(false, Ordering::SeqCst) {
        log::info!("window reload: replacing best with {count} products after navigation to {url}");
        state.best = Some(detection);
        state.tracker.reset_to(count);
        (state.on_growth)(state.best.as_ref().expect("best was just set"));
        return Ok(count);
    }
    if state.best.as_ref().is_none_or(|b| count > b.products.len()) {
        log::info!("new best: {count} products (was {})", price_hunter_domain::capture::count_of(&state.best));
        state.best = Some(detection);
        (state.on_growth)(state.best.as_ref().expect("best was just set"));
    }
    Ok(price_hunter_domain::capture::count_of(&state.best))
}

/// Polls the product count until it exceeds `before` (the count from before a
/// load-more action) or `timeout` elapses, updating `state.best` and firing
/// `on_growth` whenever the count grows. Returns the current best count.
async fn wait_for_growth(
    driver: &WebDriver,
    state: &mut ScrapeState<'_>,
    before: usize,
    timeout: Duration,
) -> Result<usize> {
    let deadline = tokio::time::Instant::now() + timeout;
    loop {
        let count = detect_products(driver, state).await?;
        if count > before {
            log::info!("product count grew from {before} to {count}");
            return Ok(count);
        }
        if tokio::time::Instant::now() >= deadline {
            log::info!(
                "waited {timeout:?} for product count to grow from {before}, current = {count}"
            );
            return Ok(count);
        }
        tokio::time::sleep(POLL_INTERVAL).await;
    }
}
