//! Load-more button/link heuristics.

/// Common load-more selectors tried when no explicit selector is given.
pub const HEURISTIC_SELECTORS: &[&str] = &[
    "[data-role='show-more']",
    "[data-role='load-more']",
    "[data-testid='load-more']",
    "[data-testid='show-more']",
    ".load-more",
    ".loadMore",
    ".load_more",
    ".btn-load-more",
    ".show-more",
    ".showMore",
    ".pagination-next",
];

/// Common load-more button/link texts (matched case-insensitively).
pub const HEURISTIC_TEXTS: &[&str] = &[
    "cargar más",
    "cargar mas",
    "ver más",
    "ver mas",
    "load more",
    "show more",
    "mostrar más",
    "mostrar mas",
    "ver todos",
];

/// Whether `text` matches a known load-more phrase (case-insensitively).
pub fn text_matches_heuristic(text: &str) -> bool {
    HEURISTIC_TEXTS
        .iter()
        .any(|t| text.to_lowercase().contains(t))
}
