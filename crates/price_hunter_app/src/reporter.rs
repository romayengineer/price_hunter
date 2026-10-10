//! Stdout progress reporting for long backfills. The application layer stays
//! silent — progress flows through [`Reporter`] and results are printed by the
//! [`crate::commands`] that own user-facing output.

use price_hunter_usecases::reporter::Reporter;

/// Redraws a `Progress: X.XX%` line in place (carriage return) without
/// spamming the terminal — only rewrites when the rounded percentage changes.
pub struct StdoutReporter {
    last_pct: f64,
}

impl StdoutReporter {
    /// Starts a reporter that has not emitted any progress yet.
    pub fn new() -> Self {
        Self { last_pct: -1.0 }
    }
}

impl Default for StdoutReporter {
    fn default() -> Self {
        Self::new()
    }
}

impl Reporter for StdoutReporter {
    fn progress(&mut self, done: usize, total: usize) {
        let Some(pct) = price_hunter_usecases::reporter::progress_pct(done, total) else {
            println!();
            return;
        };
        if !price_hunter_usecases::reporter::should_emit_progress(self.last_pct, pct) {
            return;
        }
        self.last_pct = pct;
        use std::io::Write;
        print!("\rProgress: {pct:.2}%");
        let _ = std::io::stdout().flush();
    }

    fn finish(&mut self) {
        println!();
    }
}
