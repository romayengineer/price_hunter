//! Per-collection PocketBase table shapes (one module per table group).

#![deny(missing_docs)]

pub(crate) mod brands;
pub(crate) mod collections;
pub(crate) mod matches;
pub(crate) mod prices;
pub(crate) mod products;
pub(crate) mod providers;

pub(crate) use brands::BrandPayload;
pub(crate) use collections::*;
pub(crate) use matches::{MatchListResponse, ProviderMatchPayload};
pub(crate) use prices::{PriceRow, ProviderPricePayload, ProviderPriceRow};
pub(crate) use products::{
    BrandLinkPayload, ProductImagePayload, ProductImageRow, ProductImportPayload, ProductImportRow,
    ProductLinkPayload, ProviderProductPayload, RowOutcome,
};
pub(crate) use providers::{ProviderPayload, ScrapePayload, ScrapeRow};
