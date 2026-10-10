//! Browse session: opens a real, user-controlled browser and polls it for
//! captures in the background, persisting each new grid to a JSON file and
//! to PocketBase.

use std::time::Duration;

use anyhow::Context;
use thirtyfour::prelude::*;

use price_hunter_browser as browser;
use price_hunter_browser::instance::InstanceGuard;
use price_hunter_capture as capture;
use price_hunter_core::domain::detect::{self, Detection, Product};
use price_hunter_domain::ports::{BrandCatalog, ProductCatalog};
use price_hunter_store::Store;

use crate::connect;

/// Opens a real, user-controlled browser and polls it for captures in the
/// background, persisting each new grid to a JSON file and to PocketBase.
pub async fn browse(url: Option<String>) -> anyhow::Result<()> {
    let store = connect()?;
    println!("Persisting captures to PocketBase via its API");
    let _instance = InstanceGuard::acquire().context("cannot take single-instance lock")?;
    let driver = browser::launch().await?;
    run_session(&driver, url, store).await?;
    driver.quit().await.map_err(Into::into)
}

/// Drives the browser poll loop until the window is closed.
async fn run_session(driver: &WebDriver, url: Option<String>, store: Store) -> anyhow::Result<()> {
    navigate_to_arg(driver, url).await;

    println!("Browser is open and under your control. Close the window (or Ctrl+C) to exit.");

    let mut state = LoopState {
        last_source: None,
        detection: None,
        seen: std::collections::HashSet::new(),
        store,
    };
    while !poll_closed(driver).await {
        refresh(driver, &mut state).await;
    }
    Ok(())
}

struct LoopState {
    last_source: Option<String>,
    detection: Option<Detection>,
    seen: std::collections::HashSet<String>,
    store: Store,
}

async fn navigate_to_arg(driver: &WebDriver, url: Option<String>) {
    let Some(url) = url else {
        return;
    };
    open(driver, &url).await;
}

async fn open(driver: &WebDriver, url: &str) {
    match driver.goto(url).await {
        Ok(_) => println!("Opened {url}."),
        Err(e) => eprintln!(
            "Could not navigate to {url}: {e}\nThe browser is still open — type the address there."
        ),
    }
}

async fn poll_closed(driver: &WebDriver) -> bool {
    tokio::time::sleep(Duration::from_secs(2)).await;
    driver.current_url().await.is_err()
}

async fn refresh(driver: &WebDriver, state: &mut LoopState) {
    let source = driver.source().await.ok();
    update_state(state, source);
    capture_if_needed(driver, state).await;
}

#[allow(clippy::cognitive_complexity)]
fn detect_grid_best(source: &str, store: &Store) -> Option<Detection> {
    if let Ok(brands) = store.list_brands()
        && !brands.is_empty()
        && let Some(d) = detect::detect_grid_with_brands(
            source,
            &brands.into_iter().map(|b| b.name).collect::<Vec<_>>(),
        )
    {
        return Some(d);
    }
    if let Ok(products) = store.list_products()
        && !products.is_empty()
        && let Some(d) = detect::detect_grid_with_products(source, &products)
    {
        return Some(d);
    }
    detect::detect_grid(source)
}

fn update_state(state: &mut LoopState, source: Option<String>) {
    let Some(source) = source else {
        return;
    };
    if !price_hunter_domain::capture::source_changed(state.last_source.as_deref(), &source) {
        return;
    }
    state.last_source = Some(source.clone());
    if let Some(detection) = detect_grid_best(&source, &state.store) {
        state.detection = Some(detection);
    }
}

async fn capture_if_needed(driver: &WebDriver, state: &mut LoopState) {
    let detection = match &state.detection {
        Some(d) => d.clone(),
        None => return,
    };
    let delta = price_hunter_domain::model::product_delta(&detection.products, &mut state.seen);
    if delta.is_empty() {
        return;
    }
    log::info!("new products {}", delta.len());
    let url = driver
        .current_url()
        .await
        .map(|u| u.to_string())
        .unwrap_or_default();
    let delta_detection = price_hunter_domain::capture::build_capture_delta(&detection, &delta);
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
            price_hunter_domain::capture::rollback_seen(&mut state.seen, delta);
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
