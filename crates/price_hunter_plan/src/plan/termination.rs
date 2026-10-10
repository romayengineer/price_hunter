//! Termination rules: no-growth tracking and step budgets.

/// Default number of consecutive rounds without product-count growth before the
/// listing is declared exhausted.
pub const NO_GROWTH_LIMIT: usize = 3;

/// Default maximum number of load-more steps, as a safety valve against
/// runaway infinite scroll.
pub const MAX_STEPS: usize = 200;

/// Tracks the "product count stopped increasing" termination rule.
#[derive(Debug)]
pub struct NoGrowthTracker {
    limit: usize,
    best: usize,
    rounds: usize,
}

impl NoGrowthTracker {
    /// A tracker that lets `limit` consecutive non-growing rounds pass before
    /// declaring the listing exhausted.
    pub fn new(limit: usize) -> Self {
        Self {
            limit: limit.max(1),
            best: 0,
            rounds: 0,
        }
    }

    /// Records the latest detected product count. Returns `true` while scraping
    /// should continue — i.e. until the count has failed to grow for `limit`
    /// consecutive rounds.
    pub fn record(&mut self, count: usize) -> bool {
        if count > self.best {
            self.best = count;
            self.rounds = 0;
            true
        } else {
            self.rounds += 1;
            self.rounds < self.limit
        }
    }

    /// The number of consecutive non-growing rounds so far.
    pub fn rounds(&self) -> usize {
        self.rounds
    }

    /// Resets the tracker to its initial state (no best, no stalled rounds).
    /// Used after a window reload drops earlier products from the DOM.
    pub fn reset(&mut self) {
        self.best = 0;
        self.rounds = 0;
    }

    /// Resets the tracker with `count` as the current best (no stalled rounds).
    /// Used after a window reload replaces the best grid with a smaller window.
    pub fn reset_to(&mut self, count: usize) {
        self.best = count;
        self.rounds = 0;
    }
}
