use anyhow::{Context, Result};

use price_hunter_matching::csv::parse_product_row;
use price_hunter_text::escape_filter;

use super::super::Store;
use super::super::error::Error;
use super::super::tables::{
    PRODUCTS_COLLECTION, ProductImportPayload, ProductImportRow,
};
use super::RowOutcome;

impl Store {
    /// Imports rows from a CSV with `brand,product_name` columns into the
    /// `products` collection. Rows already present (unique on
    /// `(brand, product_name)`) are skipped; the rest are created with
    /// `active = true`. Returns `(created, skipped)` counts for the caller
    /// to present.
    pub fn import_products_csv(&self, path: &std::path::Path) -> Result<(usize, usize), Error> {
        self.import_products_csv_inner(path).map_err(Error::from)
    }

    /// The `anyhow`-typed body behind [`Store::import_products_csv`].
    fn import_products_csv_inner(&self, path: &std::path::Path) -> Result<(usize, usize)> {
        let mut reader = csv::Reader::from_path(path)
            .with_context(|| format!("could not read CSV at {}", path.display()))?;
        let mut created = 0usize;
        let mut skipped = 0usize;
        for result in reader.records() {
            let record =
                result.with_context(|| format!("could not parse CSV at {}", path.display()))?;
            match self.import_csv_row(&record)? {
                RowOutcome::Created => created += 1,
                RowOutcome::Skipped => skipped += 1,
            }
        }
        Ok((created, skipped))
    }

    /// Imports one CSV row into `products`, returning whether it was created
    /// or skipped as a duplicate. `product_name` keeps the raw CSV name while
    /// `name` holds the full display name (brand + product_name).
    fn import_csv_row(&self, record: &csv::StringRecord) -> Result<RowOutcome> {
        let Some((brand, product_name, full_name)) = parse_product_row(
            record.get(0).unwrap_or_default(),
            record.get(1).unwrap_or_default(),
        ) else {
            return Ok(RowOutcome::Skipped);
        };
        if self.find_product(&brand, &product_name)?.is_some() {
            return Ok(RowOutcome::Skipped);
        }
        self.client
            .records(PRODUCTS_COLLECTION)
            .create(ProductImportPayload {
                brand,
                product_name,
                name: full_name,
                category: String::new(),
                active: true,
            })
            .call()
            .map_err(|e| anyhow::anyhow!("could not import product: {e}"))
            .map(|_| RowOutcome::Created)
    }

    /// Returns the existing canonical product for `(brand, product_name)`.
    fn find_product(
        &self,
        brand: &str,
        product_name: &str,
    ) -> Result<Option<ProductImportRow>> {
        let filter = format!(
            "brand='{}' && product_name='{}'",
            escape_filter(brand),
            escape_filter(product_name)
        );
        let existing = self
            .client
            .records(PRODUCTS_COLLECTION)
            .list()
            .filter(&filter)
            .per_page(1)
            .call::<ProductImportRow>()
            .context("could not look up product")?;
        Ok(existing.items.into_iter().next())
    }
}
