//! Port adapters over the PocketBase Record API.
//!
//! One reason to change per submodule: how one port maps to collections.

mod brands;
mod prices;
mod products;
mod providers;

use pocketbase_sdk::client::{Auth, Client};

use crate::error::Error;

/// PocketBase-backed port adapter: implements the focused domain ports
/// ([`ProductCatalog`], [`BrandCatalog`], [`ProviderCatalog`],
/// [`MatchStore`], [`PriceHistory`]) through the Record API.
///
/// Holds both transports: the SDK-typed client (`list_all`, confirm
/// lookups) and the pooled [`PbClient`](price_hunter_pb_client::PbClient)
/// (URL building + keep-alive requests).
pub struct PbRepo {
    pub(crate) client: Client<Auth>,
    pub(crate) pb: price_hunter_pb_client::PbClient,
}

impl PbRepo {
    /// Builds a repo from an authenticated SDK client plus its pooled
    /// transport (see [`price_hunter_pb_client::authenticate`]).
    pub fn new(client: Client<Auth>, pb: price_hunter_pb_client::PbClient) -> Self {
        Self { client, pb }
    }

    /// Authenticates against a running PocketBase instance.
    ///
    /// Settings come from `~/.config/price_hunter/config.toml` (see
    /// `price_hunter_config::Config`) with `POCKETBASE_URL`,
    /// `POCKETBASE_SUPERUSER_EMAIL` and `POCKETBASE_SUPERUSER_PASSWORD` env
    /// vars overriding the file. The password is required (file or env).
    pub fn connect() -> Result<Self, Error> {
        let config = price_hunter_config::Config::load()
            .map_err(|e| Error::Config(format!("{e:#}")))?
            .with_env();
        Self::connect_with(&config)
    }

    /// Authenticates with an explicit [`price_hunter_config::Config`] (DIP:
    /// callers own config loading; the repo only consumes it).
    pub fn connect_with(config: &price_hunter_config::Config) -> Result<Self, Error> {
        let (client, pb) = crate::authenticate(config)?;
        Ok(Self { client, pb })
    }

    /// The pooled transport (URL building + authenticated pooled requests).
    pub(crate) fn pb(&self) -> &price_hunter_pb_client::PbClient {
        &self.pb
    }
}
