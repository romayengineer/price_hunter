use std::collections::HashMap;

use anyhow::Result;

use price_hunter_domain::model::{Product, ProviderProductRow, ProviderRow};
use price_hunter_domain::time::{iso8601, now_secs};
use price_hunter_domain::usecases::persist::{
    price_unchanged, product_size, resolve_currency, stale_images,
};

use super::super::Store;
use price_hunter_domain::text::escape_filter;
use super::super::tables::{
    PROVIDER_PRODUCT_IMAGES_COLLECTION, PROVIDER_PRODUCT_PRICES_COLLECTION,
    PROVIDER_PRODUCTS_COLLECTION, ProductImagePayload, ProductImageRow, ProviderPricePayload,
    ProviderProductPayload,
};
use super::Page;

impl Store {
    /// Persists every product in `products` for `provider`: resolves each
    /// `provider_products` row (reusing existing ones, creating new ones),
    /// then writes its price and images. All HTTP is pooled.
    pub(crate) fn save_products(
        &self,
        provider: &ProviderRow,
        scrape_id: &str,
        products: &[Product],
    ) -> Result<()> {
        let existing = self.list_provider_products(&provider.id)?;
        let by_name: HashMap<&str, &ProviderProductRow> =
            existing.iter().map(|r| (r.name.as_str(), r)).collect();
        let by_url: HashMap<&str, &ProviderProductRow> = existing
            .iter()
            .filter(|r| !r.provider_product_url.is_empty())
            .map(|r| (r.provider_product_url.as_str(), r))
            .collect();
        let mut new_ids: HashMap<String, String> = HashMap::new();

        for product in products {
            // A single bad product must not drop the rest of the capture: log
            // and move on so the other products still land.
            if let Err(e) =
                self.save_product(provider, scrape_id, product, &by_name, &by_url, &mut new_ids)
            {
                log::error!("could not persist product {:?}: {e:#}", product.name);
            }
        }
        Ok(())
    }

    /// Resolves the `provider_products` id for one product, creating the row
    /// when neither `name` nor `provider_product_url` matches an existing one.
    /// Newly created ids are recorded in `new_ids` (keyed by name) so a
    /// duplicate name within one detection reuses the same row.
    #[allow(clippy::cognitive_complexity)]
    fn save_product(
        &self,
        provider: &ProviderRow,
        scrape_id: &str,
        product: &Product,
        by_name: &HashMap<&str, &ProviderProductRow>,
        by_url: &HashMap<&str, &ProviderProductRow>,
        new_ids: &mut HashMap<String, String>,
    ) -> Result<()> {
        let url = product.url.as_deref().unwrap_or("");
        let brand_name = product.brand.as_deref().unwrap_or("").to_string();
        let size = product_size(&product.name);
        // Prefer lookup by enriched name, then fall back to URL (handles
        // renaming from short slug "THE-DREAMER-EDT" to enriched
        // "VERSACE THE DREAMER EAU DE TOILETTE 100 ML" for juleriaque).
        let existing_by_name = by_name.get(product.name.as_str());
        let existing_by_url = if !url.is_empty() {
            by_url.get(url)
        } else {
            None
        };
        let existing = existing_by_name.or(existing_by_url);
        let existing_id = existing.map(|r| r.id.clone());
        let is_new = existing_id.is_none() && !new_ids.contains_key(&product.name);
        let provider_product_id = match existing_id {
            Some(id) => {
                // Patch name, brand_name and size if they changed (e.g. juleriaque
                // short name -> enriched full name + brand).
                if let Some(row) = existing {
                    let existing_brand = row.brand_name.as_deref().unwrap_or("");
                    let existing_name = row.name.as_str();
                    let existing_size = row.size.as_str();
                    if existing_brand != brand_name {
                        let _ = self.patch_brand_name(&id, &brand_name);
                    }
                    if existing_name != product.name.as_str() {
                        let _ = self.patch_product_name(&id, &product.name);
                    }
                    if existing_size != size {
                        let _ = self.patch_size(&id, &size);
                    }
                }
                id
            }
            None => {
                if let Some(id) = new_ids.get(&product.name) {
                    id.clone()
                } else {
                    let id =
                        self.create_provider_product(provider, url, &product.name, &brand_name, &size)?;
                    new_ids.insert(product.name.clone(), id.clone());
                    id
                }
            }
        };
        let currency = resolve_currency(
            product.currency.as_deref(),
            provider.default_currency.as_deref(),
        );
        self.create_price(&provider_product_id, scrape_id, currency, product, is_new)?;
        self.sync_images(&provider_product_id, &product.images)?;
        Ok(())
    }

    /// Creates a `provider_products` row via the pooled agent and returns its id.
    fn create_provider_product(
        &self,
        provider: &ProviderRow,
        provider_product_url: &str,
        name: &str,
        brand_name: &str,
        size: &str,
    ) -> Result<String> {
        let row = self.agent_post_json::<ProviderProductRow>(
            &self.collection_url(PROVIDER_PRODUCTS_COLLECTION),
            &serde_json::to_string(&ProviderProductPayload {
                provider_id: provider.id.clone(),
                provider_product_url: provider_product_url.to_string(),
                name: name.to_string(),
                brand_name: brand_name.to_string(),
                size: size.to_string(),
                last_seen_at: iso8601(now_secs()),
            })?,
        )?;
        Ok(row.id)
    }

    fn patch_brand_name(&self, id: &str, brand_name: &str) -> Result<()> {
        let body = serde_json::to_string(&serde_json::json!({ "brand_name": brand_name }))?;
        self.agent_patch_json::<serde_json::Value>(
            &self.record_url(PROVIDER_PRODUCTS_COLLECTION, id),
            &body,
        )?;
        Ok(())
    }

    fn patch_product_name(&self, id: &str, name: &str) -> Result<()> {
        let body = serde_json::to_string(&serde_json::json!({ "name": name }))?;
        self.agent_patch_json::<serde_json::Value>(
            &self.record_url(PROVIDER_PRODUCTS_COLLECTION, id),
            &body,
        )?;
        Ok(())
    }

    fn patch_size(&self, id: &str, size: &str) -> Result<()> {
        let body = serde_json::to_string(&serde_json::json!({ "size": size }))?;
        self.agent_patch_json::<serde_json::Value>(
            &self.record_url(PROVIDER_PRODUCTS_COLLECTION, id),
            &body,
        )?;
        Ok(())
    }

    /// Inserts a price row only when it differs from the last recorded price
    /// for this provider product. The first observation is always recorded.
    /// A row is written when `price` or `currency` changed. For a brand-new
    /// provider product (`is_new`) the price is written directly — there can be
    /// no prior observation.
    fn create_price(
        &self,
        provider_product_id: &str,
        scrape_id: &str,
        currency: String,
        product: &Product,
        is_new: bool,
    ) -> Result<()> {
        let payload = ProviderPricePayload {
            provider_product_id: provider_product_id.to_string(),
            scrape_id: scrape_id.to_string(),
            price: product.price,
            currency: currency.clone(),
            price_text: product.price_text.clone(),
        };
        if is_new {
            self.agent_post_json::<serde_json::Value>(
                &self.collection_url(PROVIDER_PRODUCT_PRICES_COLLECTION),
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
            self.records_url(PROVIDER_PRODUCT_PRICES_COLLECTION, Some(&idempotency), 1)?;
        let existing = self.agent_get_json::<Page<super::super::tables::PriceRow>>(&idem_url)?;
        if let Some(row) = existing.items.into_iter().next() {
            self.agent_patch_json::<serde_json::Value>(
                &self.record_url(PROVIDER_PRODUCT_PRICES_COLLECTION, &row.id),
                &serde_json::to_string(&payload)?,
            )?;
            return Ok(());
        }
        let last_url = self.records_url_sorted(
            PROVIDER_PRODUCT_PRICES_COLLECTION,
            &format!(
                "provider_product_id='{}'",
                escape_filter(provider_product_id)
            ),
            "-created",
            1,
        )?;
        let last = self.agent_get_json::<Page<super::super::tables::PriceRow>>(&last_url)?;
        if matches!(
            last.items.into_iter().next(),
            Some(row) if price_unchanged(row.price, &row.currency, product.price, &currency)
        ) {
            return Ok(());
        }
        self.agent_post_json::<serde_json::Value>(
            &self.collection_url(PROVIDER_PRODUCT_PRICES_COLLECTION),
            &serde_json::to_string(&payload)?,
        )?;
        Ok(())
    }

    /// Upserts the product images keyed by url and removes rows that are no
    /// longer present. Position 0 is marked as the primary image. Pooled.
    fn sync_images(&self, provider_product_id: &str, images: &[String]) -> Result<()> {
        let filter = format!(
            "provider_product_id='{}'",
            escape_filter(provider_product_id)
        );
        let url = self.records_url(PROVIDER_PRODUCT_IMAGES_COLLECTION, Some(&filter), 100)?;
        let existing = self.agent_get_json::<Page<ProductImageRow>>(&url)?;
        let existing_urls: Vec<String> =
            existing.items.iter().map(|row| row.url.clone()).collect();

        for (position, url) in images.iter().enumerate() {
            self.upsert_image(provider_product_id, position, url, &existing.items)?;
        }
        let stale = stale_images(&existing_urls, images);
        self.remove_stale_images(&existing.items, &stale)?;
        Ok(())
    }

    fn upsert_image(
        &self,
        provider_product_id: &str,
        position: usize,
        url: &str,
        existing: &[ProductImageRow],
    ) -> Result<()> {
        let payload = ProductImagePayload {
            provider_product_id: provider_product_id.to_string(),
            url: url.to_string(),
            position,
            is_primary: position == 0,
        };
        match existing.iter().find(|row| row.url == url) {
            Some(row) => {
                self.agent_patch_json::<serde_json::Value>(
                    &self.record_url(PROVIDER_PRODUCT_IMAGES_COLLECTION, &row.id),
                    &serde_json::to_string(&payload)?,
                )?;
            }
            None => {
                self.agent_post_json::<serde_json::Value>(
                    &self.collection_url(PROVIDER_PRODUCT_IMAGES_COLLECTION),
                    &serde_json::to_string(&payload)?,
                )?;
            }
        }
        Ok(())
    }

    fn remove_stale_images(&self, existing: &[ProductImageRow], images: &[String]) -> Result<()> {
        let existing_urls: Vec<String> =
            existing.iter().map(|row| row.url.clone()).collect();
        let stale = stale_images(&existing_urls, images);
        for row in existing {
            if stale.contains(&row.url) {
                self.agent_delete(&self.record_url(PROVIDER_PRODUCT_IMAGES_COLLECTION, &row.id))?;
            }
        }
        Ok(())
    }

    /// Lists every `provider_products` row for `provider_id`, paginated, via the
    /// pooled agent.
    fn list_provider_products(&self, provider_id: &str) -> Result<Vec<ProviderProductRow>> {
        let filter = format!("provider_id='{}'", escape_filter(provider_id));
        let mut items = Vec::new();
        let mut page = 1;
        loop {
            let url =
                self.records_url_paged(PROVIDER_PRODUCTS_COLLECTION, Some(&filter), 100, page)?;
            let loaded = self.agent_get_json::<Page<ProviderProductRow>>(&url)?;
            let count = loaded.items.len();
            items.extend(loaded.items);
            if count < 100 {
                break;
            }
            page += 1;
        }
        Ok(items)
    }
}
