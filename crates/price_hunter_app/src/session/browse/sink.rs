//! Capture sink for the browse session: writes JSON captures and persists
//! them to the store.

use price_hunter_capture as capture;
use price_hunter_detect::detect::{Detection, Product};
use price_hunter_store::Store;

use super::poll::LoopState;

pub(crate) async fn capture_if_needed(
    driver: &thirtyfour::prelude::WebDriver,
    state: &mut LoopState,
) {
    let detection = match &state.detection {
        Some(d) => d.clone(),
        None => return,
    };
    let delta = price_hunter_model::product_delta(&detection.products, &mut state.seen);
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
    let Some(path) = write_capture_with_rollback(state, &delta, &delta_detection, &url) else {
        return;
    };
    println!(
        "Captured {} new products (of {} total) to {}",
        delta.len(),
        detection.products.len(),
        path.display()
    );
    let capture_path = path.display().to_string();
    persist_to_store(&state.store, &url, &capture_path, &delta_detection);
}

fn write_capture_with_rollback(
    state: &mut LoopState,
    delta: &[Product],
    delta_detection: &Detection,
    url: &str,
) -> Option<std::path::PathBuf> {
    match capture::write_capture("captures", url, delta_detection) {
        Ok(path) => Some(path),
        Err(e) => {
            log::error!("Could not write capture for {url}: {e}");
            price_hunter_capture::rollback_seen(&mut state.seen, delta);
            None
        }
    }
}

fn persist_to_store(store: &Store, url: &str, capture_path: &str, detection: &Detection) {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    match store.save(url, now, capture_path, detection) {
        Ok(()) => println!("Persisted capture to the store"),
        Err(e) => log::error!("Could not persist capture to the store: {e}"),
    }
}
