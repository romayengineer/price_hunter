//! Import commands: canonical products, brands, and unmatched proposals.
//!
//! One reason to change per function: how one import command loads its input.
//! Proposal/insertion rules live in [`imports`](price_hunter_usecases::usecases::imports),
//! line layout in [`super::present`]; this module only connects, prompts and
//! prints.

use price_hunter_usecases::usecases::imports;

use super::present::format_proposal;
use crate::infra::connect;
use crate::prompt::confirm_key;

/// Imports `brand,product_name` rows from a CSV into the `products` table and
/// exits without opening a browser.
pub fn import_products(path: &std::path::Path) -> anyhow::Result<()> {
    let (store, _pb) = connect()?;
    let (created, skipped) = store.import_products_csv(path)?;
    println!("Done: {created} products imported, {skipped} skipped");
    Ok(())
}

/// Imports the canonical brand list (single CSV column) into the `brand`
/// table and exits without opening a browser.
pub fn import_brands(path: &std::path::Path) -> anyhow::Result<()> {
    let (store, _pb) = connect()?;
    let (created, skipped) = store.import_brands_csv(path)?;
    println!("Done: {created} brands imported, {skipped} skipped");
    Ok(())
}

/// Proposes canonical products from unmatched provider products (no
/// `product_id`) and inserts each one after an interactive single-key `(y/N)`
/// confirmation. `y` inserts, anything else skips. With `yes` set every
/// proposal is inserted without prompting. Exits without opening a browser.
pub fn import_unmatched(yes: bool) -> anyhow::Result<()> {
    let (store, _pb) = connect()?;
    let proposals = imports::propose_unmatched(&store)?;
    println!(
        "{} unmatched provider products become canonical product proposals",
        proposals.len()
    );
    if proposals.is_empty() {
        println!("Nothing to propose");
        return Ok(());
    }
    let summary = review_proposals(&store, &proposals, yes)?;
    println!();
    println!(
        "Done: inserted {}, skipped {} of {}",
        summary.inserted, summary.skipped, summary.total
    );
    Ok(())
}

/// Outcome of one interactive `-import-unmatched` review pass.
struct ReviewSummary {
    total: usize,
    inserted: usize,
    skipped: usize,
}

/// Walks `proposals` with a per-row `(y/N)` prompt, inserting accepted rows
/// via [`imports::insert_proposal`]. Pure interaction flow; the proposal and
/// insertion rules stay in the use-case.
fn review_proposals(
    store: &price_hunter_store::Store,
    proposals: &[imports::ProposedProduct],
    yes: bool,
) -> anyhow::Result<ReviewSummary> {
    let total = proposals.len();
    let mut inserted = 0usize;
    let mut skipped = 0usize;
    for (i, proposal) in proposals.iter().enumerate() {
        println!("{}", format_proposal(i, total, proposal));
        if review_one(store, proposal, yes)? {
            inserted += 1;
        } else {
            skipped += 1;
        }
    }
    Ok(ReviewSummary {
        total,
        inserted,
        skipped,
    })
}

/// Prompts for one proposal and inserts it when accepted. Returns whether the
/// row was inserted.
fn review_one(
    store: &price_hunter_store::Store,
    proposal: &imports::ProposedProduct,
    yes: bool,
) -> anyhow::Result<bool> {
    if !confirm_key("Insert as canonical product? (y/N)", yes)? {
        println!("      skipped");
        return Ok(false);
    }
    if imports::insert_proposal(store, proposal)? {
        println!("      inserted: {}", proposal.name);
        Ok(true)
    } else {
        println!("      already exists");
        Ok(false)
    }
}
