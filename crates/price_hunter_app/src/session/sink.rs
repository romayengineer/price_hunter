//! Shared capture sink for interactive sessions: JSON file writes plus
//! PocketBase persistence with log-and-continue failure handling.
//!
//! One reason to change: how a detected batch reaches disk and the store.
//! Both the browse poll loop and the auto-scrape driver use these helpers;
//! session-specific orchestration (deltas, rollback, progress output) stays
//! in the calling session module.

use price_hunter_detect::detect::{Detection, Product};
use price_hunter_store::Store;

/// Writes a JSON capture for `detection`, logging (never failing) on error.
pub(crate) fn write_capture_or_log(url: &str, detection: &Detection) -> Option<std::path::PathBuf> {
    match price_hunter_capture::write_capture("captures", url, detection) {
        Ok(path) => Some(path),
        Err(e) => {
            log::error!("Could not write capture for {url}: {e}");
            None
        }
    }
}

/// Persists a full `detection` capture to the store, printing on success and
/// logging on failure (never fatal for the session).
pub(crate) fn persist_capture_or_log(
    store: &Store,
    url: &str,
    capture_path: &str,
    detection: &Detection,
) {
    let now = price_hunter_model::now_secs();
    match store.save(url, now, capture_path, detection) {
        Ok(()) => println!("Persisted capture to the store"),
        Err(e) => log::error!("Could not persist capture to the store: {e}"),
    }
}

/// Persists `products` as an incremental batch, printing on success and
/// logging on failure (never fatal for the session).
pub(crate) fn persist_delta_or_log(
    store: &Store,
    url: &str,
    path: &std::path::Path,
    products: &[Product],
) {
    let now = price_hunter_model::now_secs();
    match store.save_incremental(
        url,
        now,
        &path.display().to_string(),
        products.len(),
        products,
    ) {
        Ok(()) => println!(
            "Persisted {} new products to {}",
            products.len(),
            path.display()
        ),
        Err(e) => log::error!("Could not persist capture to the store: {e}"),
    }
}

/// Writes a JSON capture for only the delta `products` and persists them to
/// the store. A failed write/save is logged, never fatal — the session
/// continues. In-memory only, so restarts re-emit all products as new.
pub(crate) fn persist_new_products(store: &Store, url: &str, products: &[Product]) {
    if products.is_empty() {
        return;
    }
    log::info!("new products {}", products.len());
    let detection = price_hunter_capture::build_delta_detection(products);
    let Some(path) = write_capture_or_log(url, &detection) else {
        return;
    };
    persist_delta_or_log(store, url, &path, products);
}
