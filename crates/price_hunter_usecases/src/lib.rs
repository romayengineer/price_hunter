//! Persistence ports plus the application use-cases that depend on them.
//! Use-cases take focused port bounds (e.g. `&(impl ProductCatalog +
//! ProviderCatalog)`, DIP) and stay side-effect-free; progress flows through
//! [`reporter::Reporter`].
//!
//! One reason to change: what the application can do with stored records.

#![deny(missing_docs)]

pub mod ports;
pub mod reporter;
pub mod usecases;

pub use ports::{BrandCatalog, MatchStore, PriceHistory, PriceStore, ProductCatalog};
pub use reporter::{NoopReporter, Reporter};
