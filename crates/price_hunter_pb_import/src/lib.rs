//! CSV imports into the canonical `products` and `brand` collections.
//!
//! One reason to change per submodule: how one table's rows are imported.
//! File reading stays here (infrastructure); row parsing lives in
//! `price_hunter_matching::csv`; presentation (`println!`) stays with the
//! CLI caller, which receives `(created, skipped)` counts.

#![deny(missing_docs)]

mod brands;
mod error;
mod products;

pub use error::Error;

/// Result of importing a single CSV row.
pub(crate) enum RowOutcome {
    /// Row was created.
    Created,
    /// Row was skipped (duplicate/header/empty).
    Skipped,
}

/// CSV importer over the PocketBase Record API (pooled transport only).
pub struct PbImporter {
    pb: price_hunter_pb_client::PbClient,
}

impl PbImporter {
    /// Builds an importer from its pooled transport (see
    /// [`price_hunter_pb_client::authenticate`]).
    pub fn new(pb: price_hunter_pb_client::PbClient) -> Self {
        Self { pb }
    }

    /// Authenticates against a running PocketBase instance (see
    /// [`price_hunter_pb_repo::PbRepo::connect_with`] for settings).
    pub fn connect_with(config: &price_hunter_config::Config) -> Result<Self, Error> {
        let (_client, pb) =
            price_hunter_pb_client::authenticate(config).map_err(|e| Error::Auth(format!("{e:#}")))?;
        Ok(Self { pb })
    }
}
