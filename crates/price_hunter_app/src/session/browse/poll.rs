//! Poll loop for the browse session: page-change detection and capture
//! triggering.
//!
//! One reason to change: when a poll counts as a page change. Capture
//! decisions live in [`super::sink`]; persistence in [`super::super::sink`].

use std::collections::HashSet;
use std::time::Duration;

use thirtyfour::prelude::*;

use price_hunter_detect::detect::Detection;
use price_hunter_store::Store;

use super::detection::detect_grid_best;
use super::sink::capture_if_needed;

/// Cached page content: the last raw HTML plus its grid detection.
pub(crate) struct PageCache {
    pub(crate) last_source: Option<String>,
    pub(crate) detection: Option<Detection>,
}

impl PageCache {
    /// Empty cache (no page seen yet).
    pub(crate) fn new() -> Self {
        Self {
            last_source: None,
            detection: None,
        }
    }
}

pub(crate) async fn poll_closed(driver: &WebDriver) -> bool {
    tokio::time::sleep(Duration::from_secs(2)).await;
    driver.current_url().await.is_err()
}

pub(crate) async fn refresh(
    driver: &WebDriver,
    cache: &mut PageCache,
    seen: &mut HashSet<String>,
    store: &Store,
) {
    let source = driver.source().await.ok();
    update_cache(cache, source, store);
    capture_if_needed(driver, cache, seen, store).await;
}

/// Re-detects the grid when `source` differs from the cached page.
pub(crate) fn update_cache(cache: &mut PageCache, source: Option<String>, store: &Store) {
    let Some(source) = source else {
        return;
    };
    if !price_hunter_capture::source_changed(cache.last_source.as_deref(), &source) {
        return;
    }
    cache.last_source = Some(source.clone());
    if let Some(detection) = detect_grid_best(&source, store) {
        cache.detection = Some(detection);
    }
}
