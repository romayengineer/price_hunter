//! Canonical product deletion command.

use std::path::PathBuf;

use anyhow::Context;
use price_hunter_usecases::ports::ProductCatalog;

use super::pages::{chunks, confirm_delete_page, page_count};
use crate::infra::connect;

/// Deletes canonical products. With a CSV path, only products whose
/// `(brand, product_name)` is absent from the CSV are removed;
/// without a path, every product is removed. Each stale product is
/// auto-unlinked from provider_products (kept unlinked) and its
/// provider_product_matches are cascade-deleted before the product row
/// itself is deleted. Prompts per 50-row page unless `yes` is set.
pub fn delete_products(path: Option<PathBuf>, yes: bool) -> anyhow::Result<()> {
    let store = connect()?;
    let stale = stale_products(&store, path.as_ref())?;
    if stale.is_empty() {
        println!("Nothing to delete");
        return Ok(());
    }
    delete_product_pages(&store, &stale, yes)
}

fn stale_products(
    store: &price_hunter_store::Store,
    path: Option<&PathBuf>,
) -> anyhow::Result<Vec<price_hunter_model::ProductRow>> {
    let all = store.list_all_products()?;
    let keys = path.map(|p| csv_product_keys(p.as_path())).transpose()?;
    Ok(price_hunter_usecases::usecases::prune::stale_products(
        all,
        keys.as_ref(),
    ))
}

fn delete_product_pages(
    store: &price_hunter_store::Store,
    stale: &[price_hunter_model::ProductRow],
    yes: bool,
) -> anyhow::Result<()> {
    println!("{} canonical products to delete", stale.len());
    let pages = page_count(stale.len());
    let mut deleted = 0usize;
    for (page_index, page) in chunks(stale).enumerate() {
        let lines: Vec<String> = page
            .iter()
            .map(|row| format!("{}\t{} [{}]", row.id, row.name, row.brand))
            .collect();
        if !confirm_delete_page(&lines, page_index, pages, yes, deleted, stale.len())? {
            return Ok(());
        }
        for row in page {
            store
                .delete_product(&row.id)
                .map_err(|e| anyhow::anyhow!("{e}"))?;
        }
        deleted += page.len();
        println!("Deleted {} rows (total {deleted})", page.len());
    }
    println!("Done: deleted {deleted} canonical products");
    Ok(())
}

/// Reads `(brand, product_name)` keys from a `brand,product_name`
/// CSV (header-aware via `csv::Reader`; row parsing lives in
/// `domain::usecases::imports::parse_product_key`).
fn csv_product_keys(path: &std::path::Path) -> anyhow::Result<std::collections::HashSet<(String, String)>> {
    let mut reader = csv::Reader::from_path(path)
        .with_context(|| format!("could not read CSV at {}", path.display()))?;
    let mut keys = std::collections::HashSet::new();
    for result in reader.records() {
        let record = result.with_context(|| format!("could not parse CSV at {}", path.display()))?;
        if let Some(key) = price_hunter_usecases::usecases::imports::parse_product_key(
            record.get(0).unwrap_or_default(),
            record.get(1).unwrap_or_default(),
        ) {
            keys.insert(key);
        }
    }
    Ok(keys)
}
