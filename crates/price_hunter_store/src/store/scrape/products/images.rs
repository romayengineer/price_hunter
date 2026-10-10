use anyhow::Result;

use price_hunter_text::escape_filter;
use price_hunter_usecases::usecases::persist::stale_images;

use crate::store::Store;
use crate::store::tables::{
    PROVIDER_PRODUCT_IMAGES_COLLECTION, ProductImagePayload, ProductImageRow,
};

use super::super::Page;

/// Syncs `provider_product_images` rows for one provider product: upserts by
/// URL (position 0 is primary) and removes rows no longer present.
///
/// One reason to change: how image rows are keyed/synced.
pub(crate) struct ImageSyncer<'a> {
    store: &'a Store,
}

impl<'a> ImageSyncer<'a> {
    pub(crate) fn new(store: &'a Store) -> Self {
        Self { store }
    }

    /// Upserts the product images keyed by url and removes rows that are no
    /// longer present. Position 0 is marked as the primary image. Pooled.
    pub(crate) fn sync_images(
        &self,
        provider_product_id: &str,
        images: &[String],
    ) -> Result<()> {
        let store = self.store;
        let filter = format!(
            "provider_product_id='{}'",
            escape_filter(provider_product_id)
        );
        let url = store.records_url(PROVIDER_PRODUCT_IMAGES_COLLECTION, Some(&filter), 100)?;
        let existing = store.agent_get_json::<Page<ProductImageRow>>(&url)?;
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
        let store = self.store;
        let payload = ProductImagePayload {
            provider_product_id: provider_product_id.to_string(),
            url: url.to_string(),
            position,
            is_primary: position == 0,
        };
        match existing.iter().find(|row| row.url == url) {
            Some(row) => {
                store.agent_patch_json::<serde_json::Value>(
                    &store.record_url(PROVIDER_PRODUCT_IMAGES_COLLECTION, &row.id),
                    &serde_json::to_string(&payload)?,
                )?;
            }
            None => {
                store.agent_post_json::<serde_json::Value>(
                    &store.collection_url(PROVIDER_PRODUCT_IMAGES_COLLECTION),
                    &serde_json::to_string(&payload)?,
                )?;
            }
        }
        Ok(())
    }

    fn remove_stale_images(
        &self,
        existing: &[ProductImageRow],
        images: &[String],
    ) -> Result<()> {
        let store = self.store;
        let existing_urls: Vec<String> =
            existing.iter().map(|row| row.url.clone()).collect();
        let stale = stale_images(&existing_urls, images);
        for row in existing {
            if stale.contains(&row.url) {
                store.agent_delete(&store.record_url(PROVIDER_PRODUCT_IMAGES_COLLECTION, &row.id))?;
            }
        }
        Ok(())
    }
}

impl Store {
    /// Upserts the product images keyed by url and removes rows that are no
    /// longer present. Position 0 is marked as the primary image. Pooled.
    pub(super) fn sync_images(&self, provider_product_id: &str, images: &[String]) -> Result<()> {
        ImageSyncer::new(self).sync_images(provider_product_id, images)
    }
}
