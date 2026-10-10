//! Persistence ports plus the application use-cases that depend on them.
//! Use-cases take focused port bounds (e.g. `&(impl ProductCatalog +
//! ProviderCatalog)`, DIP) and stay side-effect-free; progress flows through
//! [`reporter::Reporter`].
//!
//! One reason to change: what the application can do with stored records.

#![deny(missing_docs)]

pub mod domain;
pub mod ports;
pub mod reporter;
pub mod usecases;

pub use domain::ids::{as_set, is_set, linked, trimmed};
pub use ports::{BrandCatalog, MatchStore, PriceHistory, ProductCatalog, ProviderCatalog};
pub use reporter::{NoopReporter, Reporter};
