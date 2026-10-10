use price_hunter_matching::MatchCandidate;
use price_hunter_model::{PriceStoreError, ProviderProductRow};

use crate::store::Store;
use crate::store::tables::{PROVIDER_PRODUCTS_COLLECTION, ProductLinkPayload};

use super::super::to_request;

/// Linking of provider products to canonical products.
///
/// One reason to change: how `provider_products.product_id` links are
/// cleared/re-pointed from stored comparisons.
impl Store {
    /// Nulls out `product_id` on every provider product so linking can be
    /// recomputed from the stored comparison cache. Match rows are kept.
    pub(crate) fn unlink_all_rows(
        &self,
        provider_products: &[ProviderProductRow],
    ) -> Result<(), PriceStoreError> {
        for pp in provider_products {
            self.client
                .records(PROVIDER_PRODUCTS_COLLECTION)
                .update(&pp.id, ProductLinkPayload { product_id: None })
                .call()
                .map_err(|e| anyhow::anyhow!("could not clear product link: {e}"))
                .map_err(to_request)?;
        }
        Ok(())
    }

    /// Links a winning provider product to its canonical product and marks the
    /// match row as confirmed.
    pub(crate) fn link_product_row(
        &self,
        winner: &MatchCandidate,
    ) -> Result<(), PriceStoreError> {
        self.client
            .records(PROVIDER_PRODUCTS_COLLECTION)
            .update(
                &winner.provider_product_id,
                ProductLinkPayload {
                    product_id: Some(winner.product_id.clone()),
                },
            )
            .call()
            .map_err(|e| anyhow::anyhow!("could not link product: {e}"))
            .map_err(to_request)?;
        self.mark_confirmed(winner).map_err(to_request)?;
        Ok(())
    }
}
