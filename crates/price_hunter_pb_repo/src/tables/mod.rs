//! Per-collection PocketBase table shapes (one module per table group).

#![deny(missing_docs)]

pub mod brands;
pub mod canonical;
pub mod collections;
pub mod images;
pub mod matches;
pub mod prices;
pub mod provider;
pub mod providers;

pub use brands::BrandPayload;
pub use canonical::{ProductImportPayload, ProductImportRow};
pub use collections::*;
pub use images::{ProductImagePayload, ProductImageRow};
pub use matches::ProviderMatchPayload;
pub use prices::{PriceRow, ProviderPricePayload, ProviderPriceRow};
pub use provider::{BrandLinkPayload, ProductLinkPayload, ProviderProductPayload};
pub use providers::{ProviderPayload, ScrapePayload, ScrapeRow};
