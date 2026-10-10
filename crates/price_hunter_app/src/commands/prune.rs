//! Prune commands: canonical product deletion and unbranded cleanup.

use std::path::PathBuf;

use anyhow::Context;
use price_hunter_domain::ports::{ProductCatalog, ProviderCatalog};

use crate::connect;
use crate::prompt::confirm;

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
) -> anyhow::Result<Vec<price_hunter_domain::model::ProductRow>> {
    let all = store.list_all_products()?;
    let keys = path.map(|p| csv_product_keys(p.as_path())).transpose()?;
    Ok(price_hunter_domain::usecases::prune::stale_products(
        all,
        keys.as_ref(),
    ))
}

fn delete_product_pages(
    store: &price_hunter_store::Store,
    stale: &[price_hunter_domain::model::ProductRow],
    yes: bool,
) -> anyhow::Result<()> {
    println!("{} canonical products to delete", stale.len());
    let pages = price_hunter_domain::usecases::prune::page_count(stale.len());
    let mut deleted = 0usize;
    for (page_index, page) in stale
        .chunks(price_hunter_domain::usecases::prune::DELETE_PAGE_SIZE)
        .enumerate()
    {
        if !confirm_delete_page(page, page_index, pages, yes, deleted, stale.len())? {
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

fn confirm_delete_page(
    page: &[price_hunter_domain::model::ProductRow],
    page_index: usize,
    pages: usize,
    yes: bool,
    deleted: usize,
    total: usize,
) -> anyhow::Result<bool> {
    println!();
    if yes {
        println!(
            "Deleting page {}/{} ({} rows)",
            page_index + 1,
            pages,
            page.len()
        );
        return Ok(true);
    }
    println!("Next page ({} rows):", page.len());
    for (i, row) in page.iter().enumerate() {
        println!("{}. {}\t{} [{}]", i + 1, row.id, row.name, row.brand);
    }
    if !confirm(&format!("Delete these {} rows? [y/N]", page.len()), false)? {
        println!("Aborted ({} of {} deleted)", deleted, total);
        return Ok(false);
    }
    Ok(true)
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
        if let Some(key) = price_hunter_domain::usecases::imports::parse_product_key(
            record.get(0).unwrap_or_default(),
            record.get(1).unwrap_or_default(),
        ) {
            keys.insert(key);
        }
    }
    Ok(keys)
}

/// Lists provider products whose name contains no known brand and deletes
/// them in pages of 50, asking for confirmation before each page (`y` deletes
/// the page and continues; anything else aborts). With `yes` set the rows are
/// deleted without any prompt. Exits without opening a browser.
pub fn delete_unbranded(yes: bool) -> anyhow::Result<()> {
    let store = connect()?;
    let rows = price_hunter_domain::usecases::brands::unbranded_products(&store)?;
    println!(
        "{} provider products have no brand in their name",
        rows.len()
    );
    if rows.is_empty() {
        println!("Nothing to delete");
        return Ok(());
    }
    let pages = rows.len().div_ceil(50);
    let mut deleted = 0usize;
    for (page_index, page) in rows.chunks(50).enumerate() {
        println!();
        if yes {
            println!(
                "Deleting page {}/{} ({} rows)",
                page_index + 1,
                pages,
                page.len()
            );
        } else {
            println!("Next page ({} rows):", page.len());
            for (i, row) in page.iter().enumerate() {
                println!("{}. {}\t{}", i + 1, row.id, row.name);
            }
            if !confirm(&format!("Delete these {} rows? [y/N]", page.len()), false)? {
                println!("Aborted ({} of {} deleted)", deleted, rows.len());
                return Ok(());
            }
        }
        for row in page {
            store.delete_provider_product(&row.id)?;
        }
        deleted += page.len();
        println!("Deleted {} rows (total {deleted})", page.len());
    }
    println!("Done: deleted {deleted} provider products");
    Ok(())
}
