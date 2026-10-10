use anyhow::Context;

use super::super::Store;
use super::to_request;
use price_hunter_domain::text::escape_filter;
use super::super::tables::{
    PRODUCTS_COLLECTION, PROVIDER_PRODUCT_MATCHES_COLLECTION, PROVIDER_PRODUCTS_COLLECTION,
    ProductImportPayload, ProductImportRow, ProductLinkPayload,
};
use price_hunter_domain::error::PriceStoreError;
use price_hunter_domain::model::{ProductRow, ProviderMatchRow, ProviderProductRow, ProductInsert};
use price_hunter_domain::ports::ProductCatalog;

impl ProductCatalog for Store {
    fn list_products(&self) -> Result<Vec<ProductRow>, PriceStoreError> {
        self.list_all(PRODUCTS_COLLECTION, Some("active=true"), None, 100)
            .map_err(to_request)
    }

    fn list_all_products(&self) -> Result<Vec<ProductRow>, PriceStoreError> {
        self.list_all(PRODUCTS_COLLECTION, None, None, 100)
            .map_err(to_request)
    }

    /// Inserts one canonical product (active) unless a product with the same
    /// `(brand, product_name)` already exists.
    fn create_product(
        &self,
        brand: &str,
        product_name: &str,
        name: &str,
    ) -> Result<ProductInsert, PriceStoreError> {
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
            .context("could not look up product")
            .map_err(to_request)?;
        if existing.items.into_iter().next().is_some() {
            return Ok(ProductInsert::AlreadyExists);
        }
        self.client
            .records(PRODUCTS_COLLECTION)
            .create(ProductImportPayload {
                brand: brand.to_string(),
                product_name: product_name.to_string(),
                name: name.to_string(),
                category: String::new(),
                active: true,
            })
            .call()
            .map_err(|e| anyhow::anyhow!("could not create product: {e}"))
            .map_err(to_request)?;
        Ok(ProductInsert::Created)
    }

    /// Deletes one canonical product after unlinking any `provider_products`
    /// that reference it (kept unlinked) and cascade-deleting its
    /// `provider_product_matches` rows.
    fn delete_product(&self, product_id: &str) -> Result<(), PriceStoreError> {
        // 1. Null out provider_products.product_id (keep rows for re-match)
        let filter = format!("product_id='{}'", escape_filter(product_id));
        let linked: Vec<ProviderProductRow> = self
            .list_all(PROVIDER_PRODUCTS_COLLECTION, Some(&filter), None, 100)
            .map_err(|e| PriceStoreError::Request(format!("{e:#}")))?;
        for pp in linked {
            self.client
                .records(PROVIDER_PRODUCTS_COLLECTION)
                .update(&pp.id, ProductLinkPayload { product_id: None })
                .call()
                .map_err(|e| anyhow::anyhow!("could not unlink {pp_id}: {e}", pp_id = pp.id))
                .map_err(to_request)?;
        }
        // 2. Cascade-delete matches for this canonical product
        let matches: Vec<ProviderMatchRow> = self
            .list_all(PROVIDER_PRODUCT_MATCHES_COLLECTION, Some(&filter), None, 100)
            .map_err(|e| PriceStoreError::Request(format!("{e:#}")))?;
        for m in matches {
            self.agent_destroy(PROVIDER_PRODUCT_MATCHES_COLLECTION, &m.id)
                .map_err(|e| PriceStoreError::Request(format!("{e:#}")))?;
        }
        // 3. Delete the product itself
        self.agent_destroy(PRODUCTS_COLLECTION, product_id)
            .map_err(|e| PriceStoreError::Request(format!("{e:#}")))?;
        Ok(())
    }
}
