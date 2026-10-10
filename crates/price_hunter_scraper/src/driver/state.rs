//! Mutable scrape state + the window-reload signal.
//!
//! One reason to change: what the drive loop remembers between polls.
//!
//! The window-reload flag lives here (not in `strategies::windowed`) so the
//! drive loop does not depend on the windowing strategy: the strategy signals
//! via [`mark_window_reloaded`], the loop consumes via
//! [`take_window_reloaded`].

use std::sync::atomic::{AtomicBool, Ordering};

use price_hunter_detect::detect::Detection;
use price_hunter_plan::NoGrowthTracker;

use price_hunter_usecases::ports::DetectCatalog;

/// Set by the windowing strategy after a `?page=N` reload; consumed by the
/// detect step so the new window's grid replaces `best` instead of being
/// treated as a stall.
static WINDOW_RELOADED: AtomicBool = AtomicBool::new(false);

/// Signals that a window reload just happened.
pub(crate) fn mark_window_reloaded() {
    WINDOW_RELOADED.store(true, Ordering::SeqCst);
}

/// Consumes the window-reload signal, returning whether one was pending.
pub(crate) fn take_window_reloaded() -> bool {
    WINDOW_RELOADED.swap(false, Ordering::SeqCst)
}

/// Peeks at the window-reload signal without consuming it (tests).
#[cfg(test)]
pub(crate) fn window_reloaded() -> bool {
    WINDOW_RELOADED.load(Ordering::SeqCst)
}

/// Clears the window-reload signal without consuming semantics (tests).
#[cfg(test)]
pub(crate) fn reset_window_reloaded() {
    WINDOW_RELOADED.store(false, Ordering::SeqCst);
}

/// Mutable state threaded through the auto-scrape loop.
pub(crate) struct ScrapeState<'a> {
    pub(crate) best: Option<Detection>,
    pub(crate) tracker: NoGrowthTracker,
    pub(crate) last_count: usize,
    pub(crate) on_growth: Box<dyn FnMut(&Detection) + 'a>,
    pub(crate) store: Option<&'a dyn DetectCatalog>,
}

impl<'a> ScrapeState<'a> {
    /// Builds fresh loop state for one scrape pass.
    pub(crate) fn new(
        tracker: NoGrowthTracker,
        on_growth: impl FnMut(&Detection) + 'a,
        store: Option<&'a dyn DetectCatalog>,
    ) -> Self {
        Self {
            best: None,
            tracker,
            last_count: 0,
            on_growth: Box::new(on_growth),
            store,
        }
    }

    /// Current best product count (0 when nothing detected yet).
    pub(crate) fn best_count(&self) -> usize {
        price_hunter_capture::count_of(&self.best)
    }
}
