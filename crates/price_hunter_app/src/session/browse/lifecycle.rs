//! Browse session lifecycle: opens a real, user-controlled browser and
//! drives the poll loop until the window is closed.

use anyhow::Context;
use thirtyfour::prelude::*;

use price_hunter_browser as browser;
use price_hunter_browser::instance::InstanceGuard;
use price_hunter_store::Store;

use super::poll::{LoopState, poll_closed, refresh};
use crate::infra::connect;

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
