//! PocketBase port adapters: the [`ProductCatalog`], [`BrandCatalog`],
//! [`ProviderCatalog`], [`MatchStore`] and [`PriceHistory`] implementations
//! over the Record API.
//!
//! One reason to change: how domain ports map to PocketBase collections.
//! Scrape-save policy lives in `price_hunter_pb_scrape`, CSV imports in
//! `price_hunter_pb_import`; this crate only reads/writes records.

#![deny(missing_docs)]

pub mod catalog;
mod error;
pub mod matches;
pub mod tables;
pub mod transport;

use pocketbase_sdk::client::{Auth, Client};

pub use catalog::PbRepo;
pub use error::Error;
pub use price_hunter_usecases::ports::{
    BrandCatalog, MatchStore, PriceHistory, ProductCatalog, ProviderCatalog,
};

/// Maps an `anyhow` failure at the infrastructure boundary into the domain
/// port error (the domain crates stay `anyhow`-free).
pub(crate) fn to_request(e: anyhow::Error) -> price_hunter_model::PriceStoreError {
    price_hunter_model::PriceStoreError::Request(format!("{e:#}"))
}

/// Authenticates as superuser and returns the connection pair backing
/// [`PbRepo`]. Auth mechanics live in `price_hunter_pb_client`.
fn authenticate(
    config: &price_hunter_config::Config,
) -> Result<(Client<Auth>, price_hunter_pb_client::PbClient), Error> {
    price_hunter_pb_client::authenticate(config).map_err(|e| Error::Auth(format!("{e:#}")))
}
