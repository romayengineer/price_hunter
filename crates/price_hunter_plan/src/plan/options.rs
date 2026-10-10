//! Scrape timing options: settle waits and per-run refinements.

use std::time::Duration;

use super::window::DEFAULT_WINDOW_THRESHOLD;
use super::strategy::StrategyKind;

/// Default time to wait after a load-more action for the product count to grow
/// before considering the listing exhausted.
pub const SETTLE: Duration = Duration::from_secs(8);

/// How often to re-check the product count while waiting for a load to land.
pub const POLL_INTERVAL: Duration = Duration::from_secs(1);

/// Options that refine how the auto-scrape strategy is built. Applied on top of
/// the host-specific default chosen by [`super::strategy::default_strategy`].
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AutoScrapeOptions {
    /// The URL of the listing page to scrape.
    pub url: String,
    /// Force a strategy kind regardless of the site's registered default.
    pub strategy: Option<StrategyKind>,
    /// CSS selector for the load-more button (scroll-click strategy).
    pub button: Option<String>,
    /// Query parameter name for page-based pagination; empty means `page`.
    pub page_param: String,
    /// Whether to run the browser headless (no visible window).
    pub headless: bool,
    /// When the detected product count reaches this threshold on a `?page=N`
    /// URL, the same page is reloaded to drop earlier products from the DOM.
    /// `None` means [`DEFAULT_WINDOW_THRESHOLD`]; `Some(0)` disables windowing.
    pub window_threshold: Option<usize>,
}

impl AutoScrapeOptions {
    /// The effective page parameter name (defaults to `page`).
    pub fn page_param_name(&self) -> &str {
        if self.page_param.is_empty() {
            "page"
        } else {
            &self.page_param
        }
    }

    /// The effective window threshold (defaults to [`DEFAULT_WINDOW_THRESHOLD`]).
    pub fn window_threshold(&self) -> usize {
        self.window_threshold.unwrap_or(DEFAULT_WINDOW_THRESHOLD)
    }
}
