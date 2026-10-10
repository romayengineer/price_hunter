//! Reload policy: pure reload/no-reload decisions.
//!
//! One reason to change: when a window reload is (not) warranted. Delegates
//! to `price_hunter_plan`; logging of the decision lives in `reloader`.

use price_hunter_plan::{should_skip_window_reload, window_disabled};

/// Whether windowing is disabled for this URL (threshold 0 or no page param).
pub(crate) fn is_disabled(threshold: usize, url: &str, param: &str) -> bool {
    window_disabled(threshold, url, param)
}

/// Whether a reload at `total` products should be skipped (`total` below
/// `threshold`, or this page was already reloaded).
pub(crate) fn should_skip(total: usize, threshold: usize, already_reloaded: bool) -> bool {
    should_skip_window_reload(total, threshold, already_reloaded)
}
