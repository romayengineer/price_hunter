//! Detection step: catalog-aware grid detection on the live page.
//!
//! One reason to change: how page HTML becomes a product count.

use anyhow::Result;
use thirtyfour::prelude::*;

use price_hunter_detect::detect::{self, Detection};

use price_hunter_usecases::ports::DetectCatalog;

use super::state::{ScrapeState, take_window_reloaded};

#[allow(clippy::cognitive_complexity)]
pub(crate) fn detect_best_with_store(
    source: &str,
    store: Option<&dyn DetectCatalog>,
) -> Option<Detection> {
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

/// Detects products on the current page, updating `state.best` with any larger
/// grid and invoking `on_growth` when the count grows. Returns the current best
/// product count. When a memory-optimization window reload just happened
/// (see [`take_window_reloaded`]), the new window's grid replaces `best` even
/// when smaller, and the no-growth tracker is reset so subsequent growth in
/// the new window is not treated as a stall.
#[allow(clippy::cognitive_complexity)]
pub(crate) async fn detect_products(
    driver: &WebDriver,
    state: &mut ScrapeState<'_>,
) -> Result<usize> {
    let url = driver
        .current_url()
        .await
        .map(|u| u.to_string())
        .unwrap_or_default();
    let source = driver.source().await?;
    let Some(detection) = detect_best_with_store(&source, state.store) else {
        log::info!("no product grid on {url}");
        if take_window_reloaded() {
            log::info!("window reload: resetting best after navigation to {url}");
            state.best = None;
            state.tracker.reset();
            return Ok(0);
        }
        return Ok(state.best_count());
    };
    let count = detection.products.len();
    let container = &detection.container;
    log::info!(
        "detected {count} products on {url} (container: {:?}, child_count: {})",
        container.classes,
        container.child_count
    );
    if take_window_reloaded() {
        log::info!("window reload: replacing best with {count} products after navigation to {url}");
        state.best = Some(detection);
        state.tracker.reset_to(count);
        (state.on_growth)(state.best.as_ref().expect("best was just set"));
        return Ok(count);
    }
    if state.best.as_ref().is_none_or(|b| count > b.products.len()) {
        log::info!(
            "new best: {count} products (was {})",
            state.best_count()
        );
        state.best = Some(detection);
        (state.on_growth)(state.best.as_ref().expect("best was just set"));
    }
    Ok(state.best_count())
}
