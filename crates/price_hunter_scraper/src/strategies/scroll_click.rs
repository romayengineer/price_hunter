//! Scroll-down + click-load-more strategy.

use anyhow::Result;
use async_trait::async_trait;
use thirtyfour::prelude::*;

use price_hunter_domain::scrape::{HEURISTIC_SELECTORS, text_matches_heuristic};

use super::AutoScraper;

/// Scrolls down and clicks a load-more button when it appears.
///
/// The page is scrolled in viewport-sized steps; after each step a load-more
/// button is searched for. With an explicit selector the button must match it;
/// otherwise a heuristic list of common classes/aria/text is used. The step
/// reports success as soon as a button is clicked, and exhaustion once the page
/// bottom is reached without finding one.
#[derive(Debug)]
pub struct ScrollAndClick {
    selector: Option<String>,
}

impl ScrollAndClick {
    /// A scroll-and-click strategy looking for the button matching `selector`
    /// (or a heuristic when `None`).
    pub fn new(selector: Option<String>) -> Self {
        Self { selector }
    }
}

#[async_trait]
impl AutoScraper for ScrollAndClick {
    async fn next(&mut self, driver: &WebDriver) -> Result<bool> {
        loop {
            if let Some(button) = find_load_more_button(driver, self.selector.as_deref()).await? {
                log::info!("scroll-click: found load-more button, clicking");
                click_load_more(driver, &button).await?;
                return Ok(true);
            }
            if scroll_down(driver).await? {
                log::info!("scroll-click: page bottom reached, no load-more button found");
                return Ok(false);
            }
        }
    }
}

/// Clicks a load-more button robustly: scrolls it into view, then tries a
/// normal click, falling back to a JavaScript click when the browser reports
/// the click was intercepted (common when the button is at the very bottom and
/// a product image overlaps its hit area).
async fn click_load_more(driver: &WebDriver, button: &WebElement) -> Result<()> {
    let _ = button.scroll_into_view().await;
    if button.click().await.is_ok() {
        return Ok(());
    }
    let args = vec![button.to_json()?];
    let _ = driver.execute("arguments[0].click()", args).await;
    Ok(())
}

/// Finds a visible load-more button, either matching `selector` or (when no
/// selector is given) one of the heuristic selectors/texts.
async fn find_load_more_button(
    driver: &WebDriver,
    selector: Option<&str>,
) -> Result<Option<WebElement>> {
    if let Some(selector) = selector {
        return Ok(driver.find(By::Css(selector)).await.ok());
    }
    if let Some(element) = find_by_heuristic_selector(driver).await? {
        return Ok(Some(element));
    }
    Ok(find_by_heuristic_text(driver).await)
}

/// Finds the first visible element matching a heuristic load-more selector.
async fn find_by_heuristic_selector(driver: &WebDriver) -> Result<Option<WebElement>> {
    for candidate in HEURISTIC_SELECTORS {
        if let Ok(element) = driver.find(By::Css(*candidate)).await
            && element.is_displayed().await.unwrap_or(false)
        {
            return Ok(Some(element));
        }
    }
    Ok(None)
}

/// Finds the first visible button/link whose text matches a load-more phrase.
async fn find_by_heuristic_text(driver: &WebDriver) -> Option<WebElement> {
    let elements = driver.find_all(By::Css("button, a")).await.ok()?;
    for element in elements {
        if is_visible_load_more(&element).await {
            return Some(element);
        }
    }
    None
}

/// Whether the element is a visible element whose text matches a load-more
/// phrase.
async fn is_visible_load_more(element: &WebElement) -> bool {
    matches_heuristic_text(element).await && element.is_displayed().await.unwrap_or(false)
}

/// Whether the element's text matches a known load-more phrase.
async fn matches_heuristic_text(element: &WebElement) -> bool {
    let Some(text) = element.text().await.ok() else {
        return false;
    };
    text_matches_heuristic(&text)
}

/// Scrolls the page down by one viewport height. Returns `true` when the scroll
/// position did not move, meaning the page bottom was already reached.
async fn scroll_down(driver: &WebDriver) -> Result<bool> {
    let before = scroll_y(driver).await?;
    let _ = driver
        .execute(
            "window.scrollBy(0, window.innerHeight)",
            Vec::<serde_json::Value>::new(),
        )
        .await?;
    let after = scroll_y(driver).await?;
    Ok((after - before).abs() < 1.0)
}

/// The current vertical scroll offset of the page.
async fn scroll_y(driver: &WebDriver) -> Result<f64> {
    let value = driver
        .execute("return window.scrollY", Vec::<serde_json::Value>::new())
        .await?;
    Ok(value.convert::<f64>().unwrap_or(0.0))
}
