//! Import commands: canonical products, brands, and unmatched proposals.

use price_hunter_model::ProductInsert;
use price_hunter_usecases::ports::ProductCatalog;
use price_hunter_usecases::usecases::imports;

use crate::connect;
use crate::prompt::confirm_key;

/// Imports `brand,product_name` rows from a CSV into the `products` table and
/// exits without opening a browser.
pub fn import_products(path: &std::path::Path) -> anyhow::Result<()> {
    let store = connect()?;
    let (created, skipped) = store.import_products_csv(path)?;
    println!("Done: {created} products imported, {skipped} skipped");
    Ok(())
}

/// Imports the canonical brand list (single CSV column) into the `brand`
/// table and exits without opening a browser.
pub fn import_brands(path: &std::path::Path) -> anyhow::Result<()> {
    let store = connect()?;
    let (created, skipped) = store.import_brands_csv(path)?;
    println!("Done: {created} brands imported, {skipped} skipped");
    Ok(())
}

/// Proposes canonical products from unmatched provider products (no
/// `product_id`) and inserts each one after an interactive single-key `(y/N)`
/// confirmation. `y` inserts, anything else skips. With `yes` set every
/// proposal is inserted without prompting. Exits without opening a browser.
#[allow(clippy::cognitive_complexity)]
pub fn import_unmatched(yes: bool) -> anyhow::Result<()> {
    let store = connect()?;
    let proposals = imports::propose_unmatched(&store)?;
    println!(
        "{} unmatched provider products become canonical product proposals",
        proposals.len()
    );
    if proposals.is_empty() {
        println!("Nothing to propose");
        return Ok(());
    }
    let total = proposals.len();
    let mut inserted = 0usize;
    let mut skipped = 0usize;
    for (i, proposal) in proposals.iter().enumerate() {
        println!();
        let brand = if proposal.brand.is_empty() {
            "?"
        } else {
            &proposal.brand
        };
        println!(
            "{}/{}  {} | {}",
            i + 1,
            total,
            brand,
            proposal.product_name
        );
        println!("      from: {}", proposal.source_name);
        if !confirm_key("Insert as canonical product? (y/N)", yes)? {
            skipped += 1;
            println!("      skipped");
            continue;
        }
        match store.create_product(&proposal.brand, &proposal.product_name, &proposal.name)? {
            ProductInsert::Created => {
                inserted += 1;
                println!("      inserted: {}", proposal.name);
            }
            ProductInsert::AlreadyExists => {
                skipped += 1;
                println!("      already exists");
            }
        }
    }
    println!();
    println!("Done: inserted {inserted}, skipped {skipped} of {total}");
    Ok(())
}
