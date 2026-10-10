//! Cascade deletes over the pooled transport (PocketBase has none).
//!
//! One reason to change: which related rows are removed when a product or
//! provider product is deleted.

use anyhow::Result;

use price_hunter_model::{PriceStoreError, ProviderMatchRow, ProviderProductRow};
use price_hunter_text::escape_filter;

use crate::catalog::PbRepo;
use crate::tables::{
    PROVIDER_PRODUCTS_COLLECTION, PROVIDER_PRODUCT_MATCHES_COLLECTION, ProductLinkPayload,
};
use crate::to_request;

impl PbRepo {
    /// Deletes every row in `collection` that references `provider_product_id`
    /// (used to cascade-remove prices, images and match rows when a provider
    /// product is deleted).
    pub(crate) fn delete_related(
        &self,
        collection: &'static str,
        provider_product_id: &str,
    ) -> Result<()> {
        for id in self.pb.list_related_ids(collection, provider_product_id)? {
            self.pb.destroy(collection, &id)?;
        }
        Ok(())
    }

    /// Nulls out `provider_products.product_id` for rows referencing
    /// `product_id` (rows are kept unlinked for future re-matching).
    pub(crate) fn unlink_provider_products(
        &self,
        product_id: &str,
    ) -> Result<(), PriceStoreError> {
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
        Ok(())
    }

    /// Cascade-deletes the `provider_product_matches` rows referencing
    /// `product_id`.
    pub(crate) fn delete_match_rows(&self, product_id: &str) -> Result<(), PriceStoreError> {
        let filter = format!("product_id='{}'", escape_filter(product_id));
        let matches: Vec<ProviderMatchRow> = self
            .list_all(PROVIDER_PRODUCT_MATCHES_COLLECTION, Some(&filter), None, 100)
            .map_err(|e| PriceStoreError::Request(format!("{e:#}")))?;
        for m in matches {
            self.pb
                .destroy(PROVIDER_PRODUCT_MATCHES_COLLECTION, &m.id)
                .map_err(|e| PriceStoreError::Request(format!("{e:#}")))?;
        }
        Ok(())
    }
}
