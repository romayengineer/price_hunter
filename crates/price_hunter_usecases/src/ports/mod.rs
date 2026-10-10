//! Persistence ports for the application layer. Application use-cases depend on
//! these traits instead of any concrete store.
//!
//! Per ISP each port is a small focused trait (`ProductCatalog`,
//! `BrandCatalog`, `ProviderCatalog`, `MatchStore`, `PriceHistory`).
//! Use-cases take only the bounds they need (DIP); there is no composite
//! god trait.
//!
//! One reason to change: what the application can do with stored records.

mod brand;
mod match_;
mod price;
mod product;
mod provider;

pub use brand::BrandCatalog;
pub use match_::MatchStore;
pub use price::PriceHistory;
pub use product::ProductCatalog;
pub use provider::ProviderCatalog;
