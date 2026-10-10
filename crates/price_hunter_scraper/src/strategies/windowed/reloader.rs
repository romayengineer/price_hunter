//! Reload mechanics: peek at the live DOM total, navigate, signal.
//!
//! One reason to change: how a window reload is performed. Policy decisions
//! (`is_disabled`/`should_skip`) live in `policy`.

use std::collections::HashSet;

use anyhow::Result;

use price_hunter_detect::detect;
use price_hunter_plan::{extract_page, set_page_url};

use crate::driver::DriverPage;
use crate::driver::state::mark_window_reloaded;

use super::policy;

/// Peeks at the current live-DOM product count without touching loop state.
pub(crate) async fn peek_count<D: DriverPage>(driver: &D) -> Result<usize> {
    let url = driver.current_url().await.unwrap_or_default();
    let source = driver.source().await?;
    let count = detect::detect_grid(&source)
        .map(|d| d.products.len())
        .unwrap_or(0);
    log::debug!("window peek: {count} products on {url}");
    Ok(count)
}

/// Reloads the same `?page=N` URL and signals the drive loop so the new
/// window's grid replaces `best`.
pub(crate) async fn do_reload<D: DriverPage>(
    driver: &D,
    current_url: &str,
    page: u32,
    total: usize,
    param: &str,
    threshold: usize,
    reloaded: &mut HashSet<u32>,
) -> Result<bool> {
    reloaded.insert(page);
    let url = set_page_url(current_url, param, page);
    log::info!(
        "memory optimization: reloading {url} (window threshold {} reached with {total} products)",
        threshold
    );
    mark_window_reloaded();
    driver.goto(&url).await?;
    Ok(true)
}

/// Reloads the current page when the live-DOM total reaches `threshold`.
/// Returns `true` when a reload happened (counts as loop progress).
pub(crate) async fn try_reload_if_needed<D: DriverPage>(
    driver: &D,
    param: &str,
    threshold: usize,
    reloaded: &mut HashSet<u32>,
) -> Result<bool> {
    let current_url = driver.current_url().await.unwrap_or_default();
    if policy::is_disabled(threshold, &current_url, param) {
        return Ok(false);
    }
    let total = peek_count(driver).await?;
    let page = extract_page(&current_url, param).unwrap_or(1);
    if skip_with_log(total, threshold, reloaded.contains(&page), page, &current_url) {
        return Ok(false);
    }
    do_reload(driver, &current_url, page, total, param, threshold, reloaded).await
}

/// Returns whether the reload should be skipped, logging the reason.
fn skip_with_log(total: usize, threshold: usize, already: bool, page: u32, url: &str) -> bool {
    if !policy::should_skip(total, threshold, already) {
        return false;
    }
    if already && total >= threshold {
        log::debug!(
            "window: page {page} already reloaded, skipping same-url reload (total {total} >= {threshold})"
        );
    } else {
        log::debug!("window: {total} products < threshold {threshold}, continuing ({url})");
    }
    true
}
