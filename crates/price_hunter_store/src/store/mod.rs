//! Composition facade over the PocketBase crates.
//!
//! One reason to change: which sub-crate backs each public entry point.
//! Auth happens once here ([`price_hunter_pb_client::authenticate`]); port
//! reads delegate to [`PbRepo`](price_hunter_pb_repo::PbRepo), scrape saves
//! to [`PbScraper`](price_hunter_pb_scrape::PbScraper), CSV imports to
//! [`PbImporter`](price_hunter_pb_import::PbImporter).
//!
//! URL/host mapping (`price_hunter_plan`) and capture formatting
//! (`price_hunter_capture`) stay here so the sub-crates never import them.

mod error;

#[cfg(test)]
mod tests;

pub use error::Error;
pub use price_hunter_pb_import::PbImporter;
pub use price_hunter_pb_repo::PbRepo;
pub use price_hunter_pb_scrape::PbScraper;

use price_hunter_model::{Detection, Product};

/// Persists detections to a running PocketBase through its Record API using the
/// normalized schema documented in DATABASE.md (providers, scrapes,
/// provider_products, provider_product_images, provider_product_prices).
///
/// The scraper NEVER writes SQL or touches the database file directly — all
/// writes go through the PocketBase HTTP API as an authenticated superuser
/// (superusers bypass collection rules, so no app user is required).
pub struct Store {
    repo: PbRepo,
    scraper: PbScraper,
    importer: PbImporter,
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
    /// own config loading; the store only consumes it). Authenticates once and
    /// shares the token across the three sub-handles.
    pub fn connect_with(config: &price_hunter_config::Config) -> Result<Self, Error> {
        let (client, pb) =
            price_hunter_pb_client::authenticate(config).map_err(|e| Error::Auth(format!("{e:#}")))?;
        let base_url = pb.base_url().to_owned();
        let token = pb.token().to_owned();
        Ok(Self {
            repo: PbRepo::new(client, pb),
            scraper: PbScraper::new(price_hunter_pb_client::PbClient::new(&base_url, &token)),
            importer: PbImporter::new(price_hunter_pb_client::PbClient::new(&base_url, &token)),
        })
    }

    /// Persists one detection through the Record API (see
    /// [`PbScraper::save`]).
    pub fn save(
        &self,
        url: &str,
        captured_at: u64,
        capture_path: &str,
        detection: &Detection,
    ) -> Result<(), Error> {
        let host = price_hunter_plan::host_of(url);
        let container_class = price_hunter_capture::container_class(&detection.container.classes);
        self.scraper
            .save(
                url,
                &host,
                captured_at,
                capture_path,
                &container_class,
                &detection.products,
            )
            .map_err(|e| Error::Http(format!("{e:#}")))
    }

    /// Persists only `products` under a scrape row recording
    /// `total_product_count` (see [`PbScraper::save_incremental`]).
    pub fn save_incremental(
        &self,
        url: &str,
        captured_at: u64,
        capture_path: &str,
        total_product_count: usize,
        products: &[Product],
    ) -> Result<(), Error> {
        let host = price_hunter_plan::host_of(url);
        self.scraper
            .save_incremental(
                url,
                &host,
                captured_at,
                capture_path,
                total_product_count,
                products,
            )
            .map_err(|e| Error::Http(format!("{e:#}")))
    }

    /// Imports the canonical brand list from a CSV (see
    /// [`PbImporter::import_brands_csv`]).
    pub fn import_brands_csv(&self, path: &std::path::Path) -> Result<(usize, usize), Error> {
        self.importer
            .import_brands_csv(path)
            .map_err(|e| Error::Http(format!("{e:#}")))
    }

    /// Imports `brand,product_name` rows from a CSV (see
    /// [`PbImporter::import_products_csv`]).
    pub fn import_products_csv(&self, path: &std::path::Path) -> Result<(usize, usize), Error> {
        self.importer
            .import_products_csv(path)
            .map_err(|e| Error::Http(format!("{e:#}")))
    }
}

use price_hunter_model::{
    BrandRow, MatchInsert, ProductInsert, ProductRow, ProviderMatchRow, ProviderProductRow,
    ProviderRow,
};
use price_hunter_usecases::ports::{
    BrandCatalog, MatchStore, PriceHistory, ProductCatalog, ProviderCatalog,
};

impl ProductCatalog for Store {
    fn list_products(&self) -> Result<Vec<ProductRow>, price_hunter_model::PriceStoreError> {
        self.repo.list_products()
    }

    fn list_all_products(&self) -> Result<Vec<ProductRow>, price_hunter_model::PriceStoreError> {
        self.repo.list_all_products()
    }

    fn create_product(
        &self,
        brand: &str,
        product_name: &str,
        name: &str,
    ) -> Result<ProductInsert, price_hunter_model::PriceStoreError> {
        self.repo.create_product(brand, product_name, name)
    }

    fn delete_product(&self, product_id: &str) -> Result<(), price_hunter_model::PriceStoreError> {
        self.repo.delete_product(product_id)
    }
}

impl BrandCatalog for Store {
    fn list_brands(&self) -> Result<Vec<BrandRow>, price_hunter_model::PriceStoreError> {
        self.repo.list_brands()
    }
}

impl ProviderCatalog for Store {
    fn list_providers(&self) -> Result<Vec<ProviderRow>, price_hunter_model::PriceStoreError> {
        self.repo.list_providers()
    }

    fn list_provider_products(
        &self,
    ) -> Result<Vec<ProviderProductRow>, price_hunter_model::PriceStoreError> {
        self.repo.list_provider_products()
    }

    fn update_brand_link(
        &self,
        provider_product_id: &str,
        brand_id: Option<&str>,
    ) -> Result<(), price_hunter_model::PriceStoreError> {
        self.repo.update_brand_link(provider_product_id, brand_id)
    }

    fn delete_provider_product(
        &self,
        provider_product_id: &str,
    ) -> Result<(), price_hunter_model::PriceStoreError> {
        self.repo.delete_provider_product(provider_product_id)
    }
}

impl MatchStore for Store {
    fn list_above_threshold_candidates(
        &self,
    ) -> Result<Vec<price_hunter_matching::MatchCandidate>, price_hunter_model::PriceStoreError>
    {
        self.repo.list_above_threshold_candidates()
    }

    fn list_all_matches(
        &self,
        provider_products: &[ProviderProductRow],
    ) -> Result<Vec<ProviderMatchRow>, price_hunter_model::PriceStoreError> {
        self.repo.list_all_matches(provider_products)
    }

    fn create_match(
        &self,
        provider_product_id: &str,
        product_id: &str,
        score: f64,
    ) -> Result<MatchInsert, price_hunter_model::PriceStoreError> {
        self.repo
            .create_match(provider_product_id, product_id, score)
    }

    fn unlink_all(
        &self,
        provider_products: &[ProviderProductRow],
    ) -> Result<(), price_hunter_model::PriceStoreError> {
        self.repo.unlink_all(provider_products)
    }

    fn link_product(
        &self,
        winner: &price_hunter_matching::MatchCandidate,
    ) -> Result<(), price_hunter_model::PriceStoreError> {
        self.repo.link_product(winner)
    }
}

impl PriceHistory for Store {
    fn latest_price_per_provider_product(
        &self,
    ) -> Result<std::collections::HashMap<String, f64>, price_hunter_model::PriceStoreError> {
        self.repo.latest_price_per_provider_product()
    }
}
