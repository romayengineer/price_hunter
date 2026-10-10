//! Pure URL helpers (hostname extraction, `?page=N` manipulation) plus the
//! auto-scrape planning kernel (strategy selection, termination rules,
//! load-more heuristics). No browser, no I/O.
//!
//! One reason to change: how listing URLs are read and how exhaustions is judged.

#![deny(missing_docs)]

pub mod net;
pub mod plan;

pub use net::{extract_page, host_of, page_url, set_page_url, url_contains_page_param};
pub use plan::{
    DEFAULT_WINDOW_THRESHOLD, HEURISTIC_SELECTORS, HEURISTIC_TEXTS, MAX_STEPS, NO_GROWTH_LIMIT,
    NoGrowthTracker, POLL_INTERVAL, SETTLE, AutoScrapeOptions, StrategyKind, default_strategy,
    effective_strategy, needs_window, should_skip_window_reload, should_window_reload,
    strategy_kind_name, text_matches_heuristic, window_disabled,
};
