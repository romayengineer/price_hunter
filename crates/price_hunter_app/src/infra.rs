//! Binary infrastructure: connects the store, writing the config template
//! first if needed and auto-starting PocketBase in the background when it
//! is down.
//!
//! One reason to change: how the binary reaches PocketBase. Command
//! orchestration stays in [`crate::commands`]; dispatch in [`crate::run`];
//! health check, spawn flags and ownership lifetime in [`pb`].

pub mod pb;

use anyhow::Context;
use price_hunter_config::Config;
use price_hunter_store::Store;

pub use pb::OwnedPb;

/// Connects to PocketBase, auto-starting the server in the background when
/// it is not already running. The returned [`OwnedPb`] guard must be held
/// for the whole command run: it kills the server on drop only when this
/// process started it, and leaves a pre-existing server alone.
pub fn connect() -> anyhow::Result<(Store, OwnedPb)> {
    Config::ensure_template();
    let config = Config::load()
        .context("could not load config.toml")?
        .with_env();
    let owned = pb::ensure_running(&config)?;
    let store = Store::connect_with(&config).context("cannot connect to PocketBase")?;
    Ok((store, owned))
}
