//! Pure auto-scrape kernel: strategy selection, termination rules and
//! load-more heuristics. No browser, no I/O — infrastructure drives these
//! values with WebDriver.

pub mod heuristics;
pub mod options;
pub mod strategy;
pub mod termination;
pub mod window;

pub use heuristics::{HEURISTIC_SELECTORS, HEURISTIC_TEXTS, text_matches_heuristic};
pub use options::{AutoScrapeOptions, POLL_INTERVAL, SETTLE};
pub use strategy::{StrategyKind, default_strategy, effective_strategy, strategy_kind_name};
pub use termination::{MAX_STEPS, NO_GROWTH_LIMIT, NoGrowthTracker};
pub use window::{
    DEFAULT_WINDOW_THRESHOLD, needs_window, should_skip_window_reload, should_window_reload,
    window_disabled,
};

#[cfg(test)]
#[allow(clippy::cognitive_complexity)]
mod tests {
    use super::*;

    #[test]
    fn text_matches_heuristic_recognizes_load_more_phrases() {
        assert!(text_matches_heuristic("Mostrar más"));
        assert!(text_matches_heuristic("MOSTRAR MÁS"));
        assert!(text_matches_heuristic("Ver más productos"));
        assert!(text_matches_heuristic("Load more"));
    }

    #[test]
    fn text_matches_heuristic_rejects_unrelated_text() {
        assert!(!text_matches_heuristic("Añadir al carrito"));
        assert!(!text_matches_heuristic(""));
        assert!(!text_matches_heuristic("Comprar ahora"));
    }

    #[test]
    fn no_growth_tracker_stops_after_limit_stalls() {
        let mut tracker = NoGrowthTracker::new(3);
        assert!(tracker.record(30));
        assert!(tracker.record(60));
        assert!(tracker.record(60));
        assert!(tracker.record(60));
        assert!(!tracker.record(60));
    }

    #[test]
    fn no_growth_tracker_resets_on_growth() {
        let mut tracker = NoGrowthTracker::new(2);
        assert!(tracker.record(10));
        assert!(tracker.record(10));
        assert!(tracker.record(20));
        assert!(tracker.record(20));
        assert!(!tracker.record(20));
    }

    #[test]
    fn default_strategy_known_infinite_scroll_host() {
        assert_eq!(
            default_strategy("www.parfumerie.com.ar"),
            StrategyKind::InfiniteScroll
        );
        assert_eq!(
            default_strategy("www.beauty24.com.ar"),
            StrategyKind::ScrollClick
        );
        assert_eq!(default_strategy(""), StrategyKind::ScrollClick);
    }

    #[test]
    fn options_default_page_param_is_page() {
        assert_eq!(AutoScrapeOptions::default().page_param_name(), "page");
        let options = AutoScrapeOptions {
            page_param: "pg".to_string(),
            ..AutoScrapeOptions::default()
        };
        assert_eq!(options.page_param_name(), "pg");
    }

    #[test]
    fn effective_strategy_respects_host_and_override() {
        let url = "https://www.parfumerie.com.ar/fragancias";
        assert_eq!(
            effective_strategy(url, &AutoScrapeOptions::default()),
            StrategyKind::InfiniteScroll
        );
        let opts = AutoScrapeOptions {
            url: url.to_string(),
            strategy: Some(StrategyKind::Page),
            page_param: "pg".to_string(),
            ..AutoScrapeOptions::default()
        };
        assert_eq!(effective_strategy(url, &opts), StrategyKind::Page);
    }

    #[test]
    fn should_window_reload_respects_threshold_and_page() {
        assert!(should_window_reload(120, 120, true));
        assert!(should_window_reload(200, 120, true));
        assert!(!should_window_reload(119, 120, true));
        assert!(!should_window_reload(120, 120, false));
        assert!(!should_window_reload(120, 0, true));
        assert!(!should_window_reload(0, 120, true));
    }

    #[test]
    fn default_window_threshold_matches_const() {
        assert_eq!(
            AutoScrapeOptions::default().window_threshold(),
            DEFAULT_WINDOW_THRESHOLD
        );
        assert_eq!(
            AutoScrapeOptions {
                window_threshold: Some(200),
                ..AutoScrapeOptions::default()
            }
            .window_threshold(),
            200
        );
        assert_eq!(
            AutoScrapeOptions {
                window_threshold: Some(0),
                ..AutoScrapeOptions::default()
            }
            .window_threshold(),
            0
        );
    }
}
