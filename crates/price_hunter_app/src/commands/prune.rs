//! Prune commands: canonical product deletion and unbranded cleanup.
//!
//! Thin re-export over the per-command modules; all logic lives in
//! [`super::delete_products`], [`super::delete_unbranded`] and the shared
//! [`super::confirm_pages`] helpers.

pub use super::delete_products::delete_products;
pub use super::delete_unbranded::delete_unbranded;
