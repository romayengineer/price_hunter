//! PocketBase adapter: persists detections through the Record API.

use pocketbase_sdk::client::{Auth, Client};

mod error;
mod import;

pub(crate) mod repo;
mod scrape;
pub(crate) mod tables;

#[cfg(test)]
mod tests;

pub use error::Error;

/// Persists detections to a running PocketBase through its Record API using the
/// normalized schema documented in DATABASE.md (providers, scrapes,
/// provider_products, provider_product_images, provider_product_prices).
///
/// The scraper NEVER writes SQL or touches the database file directly — all
/// writes go through the PocketBase HTTP API as an authenticated superuser
/// (superusers bypass collection rules, so no app user is required).
pub struct Store {
    client: Client<Auth>,
    /// Pooled PocketBase transport. Owns URL building, auth headers and the
    /// keep-alive connection; the SDK client above is kept for the SDK-typed
    /// record calls (`list_all`, imports, confirm lookups).
    pb: price_hunter_pb_client::PbClient,
}

impl Store {
    /// Authenticates against a running PocketBase instance.
    ///
    /// Settings come from `~/.config/price_hunter/config.toml` (see
    /// `price_hunter_config::Config`) with `POCKETBASE_URL`, `POCKETBASE_SUPERUSER_EMAIL`
    /// and `POCKETBASE_SUPERUSER_PASSWORD` env vars overriding the file. The
    /// password is required (file or env).
    pub fn connect() -> Result<Self, Error> {
        let config = price_hunter_config::Config::load()
            .map_err(|e| Error::Config(format!("{e:#}")))?
            .with_env();
        Self::connect_with(&config)
    }

    /// Authenticates with an explicit [`price_hunter_config::Config`] (DIP: callers
    /// own config loading; the store only consumes it).
    pub fn connect_with(config: &price_hunter_config::Config) -> Result<Self, Error> {
        let password = config.password().map(str::to_owned).ok_or_else(|| {
            Error::Config(format!(
                "no PocketBase password configured — set the password in {} or export \
                 POCKETBASE_SUPERUSER_PASSWORD",
                price_hunter_config::Config::path().display()
            ))
        })?;
        let base_url = config.pocketbase.url.clone();
        let email = config.pocketbase.email.clone();
        let client = Client::new(&base_url)
            .superusers()
            .auth_with_password(&email, &password)
            .map_err(|e| Error::Auth(format!("could not authenticate at {base_url}: {e}")))?;
        let token = client
            .auth_token
            .clone()
            .ok_or_else(|| Error::Auth("PocketBase did not return an auth token".to_string()))?;
        let pb = price_hunter_pb_client::PbClient::new(&base_url, &token);
        Ok(Self { client, pb })
    }

    /// The pooled transport (URL building + authenticated pooled requests).
    pub(crate) fn pb(&self) -> &price_hunter_pb_client::PbClient {
        &self.pb
    }
}
