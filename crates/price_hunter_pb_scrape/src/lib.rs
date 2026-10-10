//! Scrape-save pipeline: persists detections through the Record API.
//!
//! One reason to change: the save policy (scrape row + provider upsert +
//! price/image fan-out). Port reads live in `price_hunter_pb_repo`, table
//! shapes in `price_hunter_pb_repo::tables`; this crate only appends scrape
//! data.
//!
//! The caller passes the already-resolved `host` and `container_class`
//! (URL parsing and capture formatting stay with the composition root), so
//! this crate never imports URL or capture helpers.

#![deny(missing_docs)]

mod error;
mod products;
mod providers;
mod scrapes;

pub use error::Error;

/// Incremental scrape saver over the PocketBase Record API.
///
/// Holds the pooled transport. All HTTP goes through the pooled agent so a
/// capture with many products reuses one TCP connection instead of opening a
/// fresh one per request.
pub struct PbScraper {
    pub(crate) pb: price_hunter_pb_client::PbClient,
}

impl PbScraper {
    /// Builds a saver from its pooled transport (see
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

    /// Persists one detection through the Record API:
    /// one `scrapes` record, then per detected product one `provider_products`
    /// (upserted by `(provider_id, name)` / `provider_product_url`), a
    /// `provider_product_prices` record only when the price changed, and its
    /// `provider_product_images` rows.
    pub fn save(
        &self,
        url: &str,
        host: &str,
        captured_at: u64,
        capture_path: &str,
        container_class: &str,
        products: &[price_hunter_model::Product],
    ) -> Result<(), Error> {
        let provider = self.ensure_provider(host).map_err(Error::from)?;
        let scrape = self
            .create_scrape(
                url,
                captured_at,
                capture_path,
                &provider.id,
                products.len(),
                container_class,
            )
            .map_err(Error::from)?;
        self.save_products(&provider, &scrape.id, products).map_err(Error::from)?;
        Ok(())
    }

    /// Persists only `products` (assumed new — the caller has already seen the
    /// rest) under a scrape row that records `total_product_count`. Used by the
    /// auto-scrape loop to save each newly detected batch without re-processing
    /// products saved on an earlier step.
    pub fn save_incremental(
        &self,
        url: &str,
        host: &str,
        captured_at: u64,
        capture_path: &str,
        total_product_count: usize,
        products: &[price_hunter_model::Product],
    ) -> Result<(), Error> {
        let provider = self.ensure_provider(host).map_err(Error::from)?;
        let scrape = self
            .create_scrape(
                url,
                captured_at,
                capture_path,
                &provider.id,
                total_product_count,
                "",
            )
            .map_err(Error::from)?;
        self.save_products(&provider, &scrape.id, products).map_err(Error::from)?;
        Ok(())
    }
}
