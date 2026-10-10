use std::collections::HashMap;

use crate::catalog::PbRepo;
use crate::to_request;
use crate::tables::{PROVIDER_PRODUCT_PRICES_COLLECTION, ProviderPriceRow};
use price_hunter_model::PriceStoreError;
use price_hunter_matching::persist::fold_latest_prices;
use price_hunter_usecases::ports::PriceHistory;

impl PriceHistory for PbRepo {
    fn latest_price_per_provider_product(&self) -> Result<HashMap<String, f64>, PriceStoreError> {
        let rows = self
            .list_all::<ProviderPriceRow>(
                PROVIDER_PRODUCT_PRICES_COLLECTION,
                None,
                Some("-created"),
                500,
            )
            .map_err(to_request)?;
        Ok(fold_latest_prices(
            rows.into_iter()
                .map(|row| (row.provider_product_id, row.price)),
        ))
    }
}
