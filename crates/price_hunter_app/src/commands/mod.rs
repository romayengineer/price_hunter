//! One module per command group (SRP): imports, exports, pruning, matching,
//! brands. The [`crate::run`] dispatcher calls these; all user-facing output
//! stays here while the application layer stays silent.

pub mod brands;
pub mod delete_products;
pub mod delete_unbranded;
pub mod export;
pub mod import;
pub mod matching;
pub mod pages;
pub mod prune;

pub use brands::{match_brands, report_missing_brands};
pub use export::{export_brands, export_matrix, export_products};
pub use import::{import_brands, import_products, import_unmatched};
pub use matching::{link_matches, match_products};
pub use prune::{delete_products, delete_unbranded};
