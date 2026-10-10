//! Row patches for changed names/brands/sizes.
//!
//! One reason to change: which fields are patched when a re-scrape enriches
//! a previously stored row.

use anyhow::Result;

use price_hunter_pb_repo::tables::PROVIDER_PRODUCTS_COLLECTION;

use crate::PbScraper;

impl PbScraper {
    /// Patches `brand_name` on one `provider_products` row.
    pub(crate) fn patch_brand_name(&self, id: &str, brand_name: &str) -> Result<()> {
        let body = serde_json::to_string(&serde_json::json!({ "brand_name": brand_name }))?;
        self.pb.patch_json::<serde_json::Value>(
            &self.pb.record_url(PROVIDER_PRODUCTS_COLLECTION, id),
            &body,
        )?;
        Ok(())
    }

    /// Patches `name` on one `provider_products` row.
    pub(crate) fn patch_product_name(&self, id: &str, name: &str) -> Result<()> {
        let body = serde_json::to_string(&serde_json::json!({ "name": name }))?;
        self.pb.patch_json::<serde_json::Value>(
            &self.pb.record_url(PROVIDER_PRODUCTS_COLLECTION, id),
            &body,
        )?;
        Ok(())
    }

    /// Patches `size` on one `provider_products` row.
    pub(crate) fn patch_size(&self, id: &str, size: &str) -> Result<()> {
        let body = serde_json::to_string(&serde_json::json!({ "size": size }))?;
        self.pb.patch_json::<serde_json::Value>(
            &self.pb.record_url(PROVIDER_PRODUCTS_COLLECTION, id),
            &body,
        )?;
        Ok(())
    }
}
