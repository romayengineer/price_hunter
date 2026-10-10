use anyhow::Result;

use price_hunter_domain::capture::container_class;
use price_hunter_domain::model::{Detection, Product};

use super::Store;
use super::error::Error;
use price_hunter_domain::net::host_of;

mod http;
mod products;
mod providers;

/// Generic page shape for a pooled list request.
#[derive(serde::Deserialize)]
pub(crate) struct Page<T> {
    pub(crate) items: Vec<T>,
}

impl Store {
    /// Persists one detection through the Record API:
    /// one `scrapes` record, then per detected product one `provider_products`
    /// (upserted by `(provider_id, name)` / `provider_product_url`), a
    /// `provider_product_prices` record only when the price changed, and its
    /// `provider_product_images` rows.
    ///
    /// All HTTP goes through the pooled agent so a capture with many products
    /// reuses one TCP connection instead of opening a fresh one per request
    /// (the SDK's one-shot client would exhaust macOS ephemeral ports).
    pub fn save(
        &self,
        url: &str,
        captured_at: u64,
        capture_path: &str,
        detection: &Detection,
    ) -> Result<(), Error> {
        self.save_inner(url, captured_at, capture_path, detection)?;
        Ok(())
    }

    /// Persists only `products` (assumed new — the caller has already seen the
    /// rest) under a scrape row that records `total_product_count`. Used by the
    /// auto-scrape loop to save each newly detected batch without re-processing
    /// products saved on an earlier step.
    pub fn save_incremental(
        &self,
        url: &str,
        captured_at: u64,
        capture_path: &str,
        total_product_count: usize,
        products: &[Product],
    ) -> Result<(), Error> {
        self.save_incremental_inner(
            url,
            captured_at,
            capture_path,
            total_product_count,
            products,
        )?;
        Ok(())
    }

    /// The `anyhow`-typed body behind [`Store::save`].
    fn save_inner(
        &self,
        url: &str,
        captured_at: u64,
        capture_path: &str,
        detection: &Detection,
    ) -> Result<()> {
        let host = host_of(url);
        let provider = self.ensure_provider(&host)?;
        let container_class = container_class(&detection.container.classes);
        let scrape = self.create_scrape(
            url,
            captured_at,
            capture_path,
            &provider.id,
            detection.products.len(),
            &container_class,
        )?;
        self.save_products(&provider, &scrape.id, &detection.products)?;
        Ok(())
    }

    /// The `anyhow`-typed body behind [`Store::save_incremental`].
    fn save_incremental_inner(
        &self,
        url: &str,
        captured_at: u64,
        capture_path: &str,
        total_product_count: usize,
        products: &[Product],
    ) -> Result<()> {
        let host = host_of(url);
        let provider = self.ensure_provider(&host)?;
        let scrape = self.create_scrape(
            url,
            captured_at,
            capture_path,
            &provider.id,
            total_product_count,
            "",
        )?;
        self.save_products(&provider, &scrape.id, products)?;
        Ok(())
    }
}
