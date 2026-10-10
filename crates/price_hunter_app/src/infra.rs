//! Binary infrastructure: connects the store, writing the config template
//! first if needed.
//!
//! One reason to change: how the binary reaches PocketBase. Command
//! orchestration stays in [`crate::commands`]; dispatch in [`crate::run`].

use anyhow::Context;
use price_hunter_config::Config;
use price_hunter_store::Store;

/// Connects to PocketBase, writing the config template first if needed.
pub fn connect() -> anyhow::Result<Store> {
    Config::ensure_template();
    Store::connect().context("cannot connect to PocketBase")
}
