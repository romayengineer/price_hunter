//! Canonical product deletion command.
//!
//! One reason to change: which products count as stale (keep-list CSV).
//! Stale selection lives in [`prune`](price_hunter_usecases::usecases::prune),
//! the confirm-and-delete loop in [`super::confirm_pages`].

use std::path::PathBuf;

use anyhow::Context;
use price_hunter_usecases::ports::ProductCatalog;

use super::confirm_pages::{DeleteRun, run_delete_pages};
use crate::infra::connect;

/// Deletes canonical products. With a CSV path, only products whose
/// `(brand, product_name)` is absent from the CSV are removed;
/// without a path, every product is removed. Each stale product is
/// auto-unlinked from provider_products (kept unlinked) and its
/// provider_product_matches are cascade-deleted before the product row
/// itself is deleted. Prompts per 50-row page unless `yes` is set.
pub fn delete_products(path: Option<PathBuf>, yes: bool) -> anyhow::Result<()> {
    let (store, _pb) = connect()?;
    let stale = stale_products(&store, path.as_ref())?;
    if stale.is_empty() {
        println!("Nothing to delete");
        return Ok(());
    }
    println!("{} canonical products to delete", stale.len());
    match run_delete_pages(
        &stale,
        |row| format!("{}\t{} [{}]", row.id, row.name, row.brand),
        |row| store.delete_product(&row.id).map_err(|e| anyhow::anyhow!("{e}")),
        yes,
    )? {
        DeleteRun::Completed(deleted) => println!("Done: deleted {deleted} canonical products"),
        DeleteRun::Aborted(_) => {}
    }
    Ok(())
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

/// Reads `(brand, product_name)` keys from a `brand,product_name`
/// CSV (header-aware via `csv::Reader`; row parsing lives in
/// `price_hunter_matching::csv::parse_product_key`).
fn csv_product_keys(path: &std::path::Path) -> anyhow::Result<std::collections::HashSet<(String, String)>> {
    let mut reader = csv::Reader::from_path(path)
        .with_context(|| format!("could not read CSV at {}", path.display()))?;
    let mut keys = std::collections::HashSet::new();
    for result in reader.records() {
        let record = result.with_context(|| format!("could not parse CSV at {}", path.display()))?;
        if let Some(key) = price_hunter_matching::csv::parse_product_key(
            record.get(0).unwrap_or_default(),
            record.get(1).unwrap_or_default(),
        ) {
            keys.insert(key);
        }
    }
    Ok(keys)
}
