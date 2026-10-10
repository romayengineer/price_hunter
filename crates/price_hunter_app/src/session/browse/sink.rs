//! Capture sink for the browse session: computes the unseen delta and
//! funnels it through the shared session sink.
//!
//! One reason to change: when a polled detection counts as "new". File
//! writes, store saves and failure handling live in [`super::sink`].

use std::collections::HashSet;

use price_hunter_capture as capture;
use price_hunter_detect::detect::Product;
use price_hunter_store::Store;

use super::poll::PageCache;
use super::super::sink::{persist_capture_or_log, write_capture_or_log};

pub(crate) async fn capture_if_needed(
    driver: &thirtyfour::prelude::WebDriver,
    cache: &mut PageCache,
    seen: &mut HashSet<String>,
    store: &Store,
) {
    let detection = match &cache.detection {
        Some(d) => d.clone(),
        None => return,
    };
    let delta = price_hunter_model::product_delta(&detection.products, seen);
    if delta.is_empty() {
        return;
    }
    log::info!("new products {}", delta.len());
    let url = driver
        .current_url()
        .await
        .map(|u| u.to_string())
        .unwrap_or_default();
    let delta_detection = price_hunter_capture::build_capture_delta(&detection, &delta);
    let Some(path) = write_capture_with_rollback(seen, &delta, &delta_detection, &url) else {
        return;
    };
    println!(
        "Captured {} new products (of {} total) to {}",
        delta.len(),
        detection.products.len(),
        path.display()
    );
    let capture_path = path.display().to_string();
    persist_capture_or_log(store, &url, &capture_path, &delta_detection);
}

/// Writes the delta capture, rolling back the `seen` set on failure so the
/// products are retried on the next poll instead of silently dropped.
fn write_capture_with_rollback(
    seen: &mut HashSet<String>,
    delta: &[Product],
    delta_detection: &price_hunter_detect::detect::Detection,
    url: &str,
) -> Option<std::path::PathBuf> {
    match write_capture_or_log(url, delta_detection) {
        Some(path) => Some(path),
        None => {
            capture::rollback_seen(seen, delta);
            None
        }
    }
}
