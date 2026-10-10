//! Poll loop for the browse session: page-change detection and capture
//! triggering.

use std::time::Duration;

use thirtyfour::prelude::*;

use price_hunter_detect::detect::Detection;
use price_hunter_store::Store;

use super::detection::detect_grid_best;
use super::sink::capture_if_needed;

pub(crate) struct LoopState {
    pub(crate) last_source: Option<String>,
    pub(crate) detection: Option<Detection>,
    pub(crate) seen: std::collections::HashSet<String>,
    pub(crate) store: Store,
}

pub(crate) async fn poll_closed(driver: &WebDriver) -> bool {
    tokio::time::sleep(Duration::from_secs(2)).await;
    driver.current_url().await.is_err()
}

pub(crate) async fn refresh(driver: &WebDriver, state: &mut LoopState) {
    let source = driver.source().await.ok();
    update_state(state, source);
    capture_if_needed(driver, state).await;
}

pub(crate) fn update_state(state: &mut LoopState, source: Option<String>) {
    let Some(source) = source else {
        return;
    };
    if !price_hunter_capture::source_changed(state.last_source.as_deref(), &source) {
        return;
    }
    state.last_source = Some(source.clone());
    if let Some(detection) = detect_grid_best(&source, &state.store) {
        state.detection = Some(detection);
    }
}
