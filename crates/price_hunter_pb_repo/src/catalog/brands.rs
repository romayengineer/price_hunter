use crate::catalog::PbRepo;
use crate::to_request;
use crate::tables::BRANDS_COLLECTION;
use price_hunter_model::PriceStoreError;
use price_hunter_model::BrandRow;
use price_hunter_usecases::ports::BrandCatalog;

impl BrandCatalog for PbRepo {
    fn list_brands(&self) -> Result<Vec<BrandRow>, PriceStoreError> {
        self.list_all(BRANDS_COLLECTION, None, None, 500)
            .map_err(to_request)
    }
}
