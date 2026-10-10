//! Windowed `?page=N` reloads that keep memory bounded.

/// Default product count at which a `?page=N` listing reloads the same page
/// to drop earlier products from the DOM and keep memory bounded. Applies
/// only when the URL query contains the page parameter. Override with
/// `-window-threshold <n>` (0 disables windowing).
pub const DEFAULT_WINDOW_THRESHOLD: usize = 80;

/// Whether a window reload should be triggered: count has reached the
/// threshold and the URL is a paginated `?page=N` listing.
pub fn should_window_reload(count: usize, threshold: usize, has_page_param: bool) -> bool {
    has_page_param && threshold != 0 && count >= threshold
}

/// Whether windowing is disabled for `url` (threshold 0 or no page param).
pub fn window_disabled(threshold: usize, url: &str, param: &str) -> bool {
    use crate::net::url_contains_page_param;
    threshold == 0 || !url_contains_page_param(url, param)
}

/// Whether a same-page reload should be skipped: the count is under the
/// threshold or this page was already reloaded once.
pub fn should_skip_window_reload(total: usize, threshold: usize, already_reloaded: bool) -> bool {
    if !should_window_reload(total, threshold, true) {
        return true;
    }
    already_reloaded
}

/// Whether a concrete strategy should be wrapped with windowing
/// (`threshold != 0`).
pub fn needs_window(threshold: usize) -> bool {
    threshold != 0
}
