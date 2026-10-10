//! Unbranded provider-product cleanup command.

use price_hunter_usecases::ports::ProviderCatalog;

use super::pages::{chunks, confirm_delete_page, page_count};
use crate::infra::connect;

/// Lists provider products whose name contains no known brand and deletes
/// them in pages of 50, asking for confirmation before each page (`y` deletes
/// the page and continues; anything else aborts). With `yes` set the rows are
/// deleted without any prompt. Exits without opening a browser.
pub fn delete_unbranded(yes: bool) -> anyhow::Result<()> {
    let store = connect()?;
    let rows = price_hunter_usecases::usecases::brands::unbranded_products(&store)?;
    println!(
        "{} provider products have no brand in their name",
        rows.len()
    );
    if rows.is_empty() {
        println!("Nothing to delete");
        return Ok(());
    }
    let pages = page_count(rows.len());
    let mut deleted = 0usize;
    for (page_index, page) in chunks(&rows).enumerate() {
        let lines: Vec<String> = page
            .iter()
            .map(|row| format!("{}\t{}", row.id, row.name))
            .collect();
        if !confirm_delete_page(&lines, page_index, pages, yes, deleted, rows.len())? {
            return Ok(());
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
