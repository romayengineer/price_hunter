//! Preparation helpers for fuzzy matching: precompute comparison entries
//! per canonical and provider product.

use std::collections::HashMap;

use price_hunter_matching::{brand_from_name, brand_key, pp_match_key, prepare_name};
use price_hunter_matching::{PreparedProduct, PreparedProvider};
use price_hunter_model::{BrandRow, ProductRow, ProviderProductRow};

/// Precomputes one comparison entry per canonical product (display-name key
/// plus brand group; `""` = unknown brand).
pub(crate) fn prepare_products(products: &[ProductRow]) -> Vec<PreparedProduct> {
    products
        .iter()
        .enumerate()
        .map(|(index, product)| PreparedProduct {
            index,
            name: prepare_name(&product.name),
            brand: brand_key(&product.brand),
        })
        .collect()
}

/// Precomputes one comparison entry per provider product (size-stripped name
/// key plus resolved brand; `None` = unknown brand, compared against every
/// group). Brand resolution, in order: the linked product's brand, the
/// assigned `brand_id` via the brand table, the raw `brand_name` matched
/// exactly against the brand table, then a fuzzy brand guessed from the
/// name. Anything unresolved stays unknown (full scan, no recall lost).
pub(crate) fn prepare_providers(
    provider_products: &[ProviderProductRow],
    products: &[ProductRow],
    brands: &[BrandRow],
) -> Vec<PreparedProvider> {
    let brand_name_by_id: HashMap<&str, &str> = brands
        .iter()
        .map(|b| (b.id.as_str(), b.name.as_str()))
        .collect();
    let product_brand_by_id: HashMap<&str, &str> = products
        .iter()
        .map(|p| (p.id.as_str(), p.brand.as_str()))
        .collect();
    let table_keys: HashMap<String, String> = brands
        .iter()
        .map(|b| (brand_key(&b.name), brand_key(&b.name)))
        .collect();
    let brand_candidates: Vec<(String, String)> = brands
        .iter()
        .map(|b| (b.id.clone(), b.name.clone()))
        .collect();
    provider_products
        .iter()
        .enumerate()
        .map(|(index, pp)| PreparedProvider {
            index,
            name: prepare_name(&pp_match_key(&pp.name)),
            brand: resolve_provider_brand(
                pp,
                &product_brand_by_id,
                &brand_name_by_id,
                &table_keys,
                &brand_candidates,
            ),
        })
        .collect()
}

/// Resolves one provider product to a canonical brand key (`None` unknown).
pub(crate) fn resolve_provider_brand(
    pp: &ProviderProductRow,
    product_brand_by_id: &HashMap<&str, &str>,
    brand_name_by_id: &HashMap<&str, &str>,
    table_keys: &HashMap<String, String>,
    brand_candidates: &[(String, String)],
) -> Option<String> {
    if let Some(product_id) = pp.product_id.as_deref().filter(|s| !s.is_empty())
        && let Some(brand) = product_brand_by_id.get(product_id)
        && !brand.trim().is_empty()
    {
        return Some(brand_key(brand));
    }
    if let Some(brand_id) = pp.brand_id.as_deref().filter(|s| !s.is_empty())
        && let Some(name) = brand_name_by_id.get(brand_id)
    {
        return Some(brand_key(name));
    }
    if let Some(raw) = pp.brand_name.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        let key = brand_key(raw);
        if table_keys.contains_key(&key) {
            return Some(key);
        }
    }
    brand_from_name(&pp.name, brand_candidates).map(|name| brand_key(&name))
}
