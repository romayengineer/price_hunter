use anyhow::Result;

use price_hunter_model::Product;
use price_hunter_text::escape_filter;
use price_hunter_usecases::usecases::persist::price_unchanged;

use crate::store::Store;
use crate::store::tables::{
    PROVIDER_PRODUCT_PRICES_COLLECTION, PriceRow, ProviderPricePayload,
};

use super::super::Page;

/// Writes `provider_product_prices` rows: new products always, existing ones
/// only when the price changed (with per-scrape idempotency).
///
/// One reason to change: the "only when changed" / idempotency policy.
pub(crate) struct PriceWriter<'a> {
    store: &'a Store,
}

impl<'a> PriceWriter<'a> {
    pub(crate) fn new(store: &'a Store) -> Self {
        Self { store }
    }

    /// Inserts a price row only when it differs from the last recorded price
    /// for this provider product. The first observation is always recorded.
    /// A row is written when `price` or `currency` changed. For a brand-new
    /// provider product (`is_new`) the price is written directly — there can be
    /// no prior observation.
    pub(crate) fn create_price(
        &self,
        provider_product_id: &str,
        scrape_id: &str,
        currency: String,
        product: &Product,
        is_new: bool,
    ) -> Result<()> {
        let store = self.store;
        let payload = ProviderPricePayload {
            provider_product_id: provider_product_id.to_string(),
            scrape_id: scrape_id.to_string(),
            price: product.price,
            currency: currency.clone(),
            price_text: product.price_text.clone(),
        };
        if is_new {
            store.agent_post_json::<serde_json::Value>(
                &store.collection_url(PROVIDER_PRODUCT_PRICES_COLLECTION),
                &serde_json::to_string(&payload)?,
            )?;
            return Ok(());
        }
        // Existing product: keep idempotency for this scrape and the
        // "only when changed" rule.
        let idempotency = format!(
            "provider_product_id='{}' && scrape_id='{}'",
            escape_filter(provider_product_id),
            escape_filter(scrape_id)
        );
        let idem_url =
            store.records_url(PROVIDER_PRODUCT_PRICES_COLLECTION, Some(&idempotency), 1)?;
        let existing = store.agent_get_json::<Page<PriceRow>>(&idem_url)?;
        if let Some(row) = existing.items.into_iter().next() {
            store.agent_patch_json::<serde_json::Value>(
                &store.record_url(PROVIDER_PRODUCT_PRICES_COLLECTION, &row.id),
                &serde_json::to_string(&payload)?,
            )?;
            return Ok(());
        }
        let last_url = store.records_url_sorted(
            PROVIDER_PRODUCT_PRICES_COLLECTION,
            &format!(
                "provider_product_id='{}'",
                escape_filter(provider_product_id)
            ),
            "-created",
            1,
        )?;
        let last = store.agent_get_json::<Page<PriceRow>>(&last_url)?;
        if matches!(
            last.items.into_iter().next(),
            Some(row) if price_unchanged(row.price, &row.currency, product.price, &currency)
        ) {
            return Ok(());
        }
        store.agent_post_json::<serde_json::Value>(
            &store.collection_url(PROVIDER_PRODUCT_PRICES_COLLECTION),
            &serde_json::to_string(&payload)?,
        )?;
        Ok(())
    }
}

impl Store {
    /// Inserts a price row only when it differs from the last recorded price
    /// for this provider product. The first observation is always recorded.
    /// A row is written when `price` or `currency` changed. For a brand-new
    /// provider product (`is_new`) the price is written directly — there can be
    /// no prior observation.
    pub(super) fn create_price(
        &self,
        provider_product_id: &str,
        scrape_id: &str,
        currency: String,
        product: &Product,
        is_new: bool,
    ) -> Result<()> {
        PriceWriter::new(self).create_price(
            provider_product_id,
            scrape_id,
            currency,
            product,
            is_new,
        )
    }
}
