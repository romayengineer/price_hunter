use super::super::Store;
use super::to_request;
use super::super::tables::BRANDS_COLLECTION;
use price_hunter_domain::error::PriceStoreError;
use price_hunter_domain::model::BrandRow;
use price_hunter_domain::ports::BrandCatalog;

impl BrandCatalog for Store {
    fn list_brands(&self) -> Result<Vec<BrandRow>, PriceStoreError> {
        self.list_all(BRANDS_COLLECTION, None, None, 500)
            .map_err(to_request)
    }
}
