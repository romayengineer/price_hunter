//! Unbranded provider-product cleanup command.
//!
//! One reason to change: which rows count as unbranded. Selection lives in
//! [`unbranded_products`](price_hunter_usecases::usecases::brands::unbranded_products),
//! the confirm-and-delete loop in [`super::confirm_pages`].

use price_hunter_usecases::ports::ProviderCatalog;

use super::confirm_pages::{DeleteRun, run_delete_pages};
use crate::infra::connect;

/// Lists provider products whose name contains no known brand and deletes
/// them in pages of 50, asking for confirmation before each page (`y` deletes
/// the page and continues; anything else aborts). With `yes` set the rows are
/// deleted without any prompt. Exits without opening a browser.
pub fn delete_unbranded(yes: bool) -> anyhow::Result<()> {
    let (store, _pb) = connect()?;
    let rows = price_hunter_usecases::usecases::brands::unbranded_products(&store)?;
    println!(
        "{} provider products have no brand in their name",
        rows.len()
    );
    if rows.is_empty() {
        println!("Nothing to delete");
        return Ok(());
    }
    match run_delete_pages(
        &rows,
        |row| format!("{}\t{}", row.id, row.name),
        |row| store.delete_provider_product(&row.id).map_err(|e| anyhow::anyhow!("{e}")),
        yes,
    )? {
        DeleteRun::Completed(deleted) => println!("Done: deleted {deleted} provider products"),
        DeleteRun::Aborted(_) => {}
    }
    Ok(())
}
