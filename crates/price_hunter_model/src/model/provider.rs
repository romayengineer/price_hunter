//! Provider-side records scraped from stores.

use serde::Deserialize;

/// A provider product scraped from a store.
#[derive(Default, Deserialize, Debug)]
pub struct ProviderProductRow {
    /// The record id.
    pub id: String,
    /// The provider (`providers`) record id.
    pub provider_id: String,
    /// The scraped product name.
    pub name: String,
    /// The provider product URL slug, when captured.
    #[serde(default)]
    pub provider_product_url: String,
    /// The linked canonical product id, when set.
    pub product_id: Option<String>,
    /// The assigned brand id, when set.
    pub brand_id: Option<String>,
    /// The raw brand text extracted during scraping, when captured.
    /// Persisted as `provider_products.brand_name`; later resolved to
    /// `brand_id` by `match_brands` when the brand exists in the table.
    #[serde(default)]
    pub brand_name: Option<String>,
    /// The normalized size (e.g. `100 ml`), empty when unknown.
    #[serde(default)]
    pub size: String,
}

/// A provider (store) known to the system.
#[derive(Default, Deserialize, Debug)]
pub struct ProviderRow {
    /// The record id.
    pub id: String,
    /// The provider's hostname.
    pub domain: String,
    /// The provider's display name.
    pub name: String,
    /// Whether the provider is active.
    pub enabled: bool,
    /// The provider's default currency code, when known.
    pub default_currency: Option<String>,
}
