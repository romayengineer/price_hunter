use std::collections::HashMap;

use super::super::Store;
use super::to_request;
use super::super::tables::{PROVIDER_PRODUCT_PRICES_COLLECTION, ProviderPriceRow};
use price_hunter_domain::error::PriceStoreError;
use price_hunter_domain::usecases::persist::fold_latest_prices;
use price_hunter_domain::ports::PriceHistory;

impl PriceHistory for Store {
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
