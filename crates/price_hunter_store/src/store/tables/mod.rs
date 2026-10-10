//! Per-collection PocketBase table shapes (one module per table group).

#![deny(missing_docs)]

pub(crate) mod brands;
pub(crate) mod canonical;
pub(crate) mod collections;
pub(crate) mod images;
pub(crate) mod matches;
pub(crate) mod prices;
pub(crate) mod provider;
pub(crate) mod providers;

pub(crate) use brands::BrandPayload;
pub(crate) use canonical::{ProductImportPayload, ProductImportRow};
pub(crate) use collections::*;
pub(crate) use images::{ProductImagePayload, ProductImageRow};
pub(crate) use matches::ProviderMatchPayload;
pub(crate) use prices::{PriceRow, ProviderPricePayload, ProviderPriceRow};
pub(crate) use provider::{BrandLinkPayload, ProductLinkPayload, ProviderProductPayload};
pub(crate) use providers::{ProviderPayload, ScrapePayload, ScrapeRow};
