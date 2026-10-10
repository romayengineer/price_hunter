//! Builds the [`AutoScraper`] strategy for a URL, applying CLI overrides on
//! top of the host-specific default.
//!
//! One reason to change: which strategy a site gets.

use price_hunter_plan::{AutoScrapeOptions, StrategyKind, effective_strategy, needs_window};

use crate::strategies::{AutoScraper, InfiniteScroll, PageParam, ScrollAndClick, WindowedAutoScraper};

/// Builds the strategy for `url`, applying CLI overrides on top of the
/// host-specific default. Any strategy is wrapped with
/// [`WindowedAutoScraper`] when windowing is enabled (`window_threshold != 0`);
/// the wrapper itself checks `current_url` for `?page=N` (or custom
/// `-page-param`) at runtime, so the same page is reloaded once the product count
/// reaches `window_threshold`, dropping earlier products from the DOM.
pub fn strategy_for(url: &str, options: &AutoScrapeOptions) -> Box<dyn AutoScraper> {
    let kind = effective_strategy(url, options);
    let inner: Box<dyn AutoScraper> = match kind {
        StrategyKind::ScrollClick => Box::new(ScrollAndClick::new(options.button.clone())),
        StrategyKind::InfiniteScroll => Box::new(InfiniteScroll),
        StrategyKind::Page => Box::new(PageParam::new(
            url.to_string(),
            options.page_param_name().to_string(),
        )),
    };
    let threshold = options.window_threshold();
    let param = options.page_param_name();
    if needs_window(threshold) {
        Box::new(WindowedAutoScraper::new(
            inner,
            param.to_string(),
            threshold,
        ))
    } else {
        inner
    }
}
