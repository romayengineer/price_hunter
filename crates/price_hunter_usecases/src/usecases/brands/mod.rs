//! Use case: assign a brand to every provider product (`match_brands`).

mod assign;
mod audit;
mod unbranded;

pub use assign::{BrandMatchSummary, match_brands};
pub use audit::{MissingBrandReport, MissingBrandRow, missing_brands};
pub use unbranded::unbranded_products;
