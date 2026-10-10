use super::super::Store;
use super::to_request;
use super::super::tables::{
    PROVIDER_PRODUCT_IMAGES_COLLECTION, PROVIDER_PRODUCT_MATCHES_COLLECTION,
    PROVIDER_PRODUCT_PRICES_COLLECTION, PROVIDER_PRODUCTS_COLLECTION, PROVIDERS_COLLECTION,
    BrandLinkPayload,
};
use price_hunter_domain::error::PriceStoreError;
use price_hunter_domain::model::{ProviderProductRow, ProviderRow};
use price_hunter_domain::ports::ProviderCatalog;

impl ProviderCatalog for Store {
    fn list_providers(&self) -> Result<Vec<ProviderRow>, PriceStoreError> {
        self.list_all(PROVIDERS_COLLECTION, None, None, 100)
            .map_err(to_request)
    }

    fn list_provider_products(&self) -> Result<Vec<ProviderProductRow>, PriceStoreError> {
        self.list_all(PROVIDER_PRODUCTS_COLLECTION, None, None, 100)
            .map_err(to_request)
    }

    fn update_brand_link(
        &self,
        provider_product_id: &str,
        brand_id: Option<&str>,
    ) -> Result<(), PriceStoreError> {
        self.client
            .records(PROVIDER_PRODUCTS_COLLECTION)
            .update(
                provider_product_id,
                BrandLinkPayload {
                    brand_id: brand_id.map(str::to_owned),
                },
            )
            .call()
            .map_err(|e| anyhow::anyhow!("could not update brand link: {e}"))
            .map_err(to_request)?;
        Ok(())
    }

    /// Deletes a provider product after removing its match candidates,
    /// images and price history (PocketBase has no cascade deletes).
    fn delete_provider_product(&self, provider_product_id: &str) -> Result<(), PriceStoreError> {
        for collection in [
            PROVIDER_PRODUCT_MATCHES_COLLECTION,
            PROVIDER_PRODUCT_IMAGES_COLLECTION,
            PROVIDER_PRODUCT_PRICES_COLLECTION,
        ] {
            self.delete_related(collection, provider_product_id)
                .map_err(to_request)?;
        }
        self.agent_destroy(PROVIDER_PRODUCTS_COLLECTION, provider_product_id)
            .map_err(to_request)?;
        Ok(())
    }
}
