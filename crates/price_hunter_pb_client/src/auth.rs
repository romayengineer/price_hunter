//! Superuser authentication against a running PocketBase.
//!
//! One reason to change: how the initial auth token is acquired from
//! config (file + env). Everything downstream takes the resulting
//! `(Client<Auth>, PbClient)` pair, so token handling lives here alone.

use pocketbase_sdk::client::{Auth, Client};

use super::PbClient;

/// Authenticates as superuser per `price_hunter_config::Config` (file with
/// env overrides) and returns the SDK client plus a pooled transport sharing
/// the same token.
///
/// The password is required (file or `POCKETBASE_SUPERUSER_PASSWORD`).
pub fn authenticate(
    config: &price_hunter_config::Config,
) -> anyhow::Result<(Client<Auth>, PbClient)> {
    let password = config.password().map(str::to_owned).ok_or_else(|| {
        anyhow::anyhow!(
            "no PocketBase password configured — set the password in {} or export \
             POCKETBASE_SUPERUSER_PASSWORD",
            price_hunter_config::Config::path().display()
        )
    })?;
    let base_url = config.pocketbase.url.clone();
    let email = config.pocketbase.email.clone();
    let client = Client::new(&base_url)
        .superusers()
        .auth_with_password(&email, &password)
        .map_err(|e| anyhow::anyhow!("could not authenticate at {base_url}: {e}"))?;
    let token = client
        .auth_token
        .clone()
        .ok_or_else(|| anyhow::anyhow!("PocketBase did not return an auth token"))?;
    Ok((client, PbClient::new(&base_url, &token)))
}
