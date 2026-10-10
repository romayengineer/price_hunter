//! Pagination strategy selection per host.

use super::options::AutoScrapeOptions;

/// The kind of site-specific pagination strategy to use.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StrategyKind {
    /// Scroll down and click a "load more" button when it appears.
    ScrollClick,
    /// Scroll to the bottom repeatedly; new products load without a button.
    InfiniteScroll,
    /// Navigate `?page=N` for increasing N until a page has no grid.
    Page,
}

/// The default strategy for a host. Unknown hosts default to scroll-click, the
/// most common "load more" pattern. Known infinite-scroll sites are listed
/// here so they get the right behavior out of the box.
pub fn default_strategy(host: &str) -> StrategyKind {
    match host {
        "www.parfumerie.com.ar"
        | "parfumerie.com.ar"
        | "perfumeriasrouge.com" => StrategyKind::InfiniteScroll,
        "www.juleriaque.com.ar"
        | "www.perfumeriasrouge.com" => StrategyKind::ScrollClick,
        _ => StrategyKind::ScrollClick,
    }
}

/// The effective strategy kind for `url` under `options`: an explicit
/// `options.strategy` wins, otherwise the host's registered default applies.
pub fn effective_strategy(url: &str, options: &AutoScrapeOptions) -> StrategyKind {
    let host = crate::net::host_of(url);
    options.strategy.unwrap_or_else(|| default_strategy(&host))
}

/// A short display name for a strategy kind, for user-facing output.
pub fn strategy_kind_name(kind: StrategyKind) -> &'static str {
    match kind {
        StrategyKind::ScrollClick => "scroll-and-click",
        StrategyKind::InfiniteScroll => "infinite scroll",
        StrategyKind::Page => "page parameter",
    }
}
