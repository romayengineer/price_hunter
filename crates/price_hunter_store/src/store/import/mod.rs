//! CSV imports into the canonical `products` and `brand` collections.
//!
//! One reason to change per submodule: how one table's rows are imported.
//! File reading stays here (infrastructure); row parsing lives in
//! `price_hunter_matching::csv`; presentation (`println!`) stays with the
//! CLI caller, which receives `(created, skipped)` counts.

mod brands;
mod products;

/// Result of importing a single CSV row.
pub(crate) enum RowOutcome {
    /// Row was created.
    Created,
    /// Row was skipped (duplicate/header/empty).
    Skipped,
}
