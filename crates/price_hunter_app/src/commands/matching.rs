//! Match commands: fuzzy product matching and link refresh.

use price_hunter_usecases::usecases::matching;

use crate::connect;
use crate::reporter::StdoutReporter;

/// Runs the fuzzy matcher against the `products` and `provider_products`
/// tables and exits without opening a browser.
pub fn match_products() -> anyhow::Result<()> {
    let store = connect()?;
    let summary = matching::match_products(&store, &mut StdoutReporter::new())?;
    let pct = price_hunter_usecases::reporter::progress_pct(
        summary.matched,
        summary.provider_products
    ).unwrap_or(100.0);
    println!(
        "Stored {} new matches ({} already stored)",
        summary.computed, summary.already_stored
    );
    println!(
        "Matched {} of {} provider products {pct:.2}%",
        summary.matched, summary.provider_products
    );
    println!("Done: {} provider products matched", summary.matched);
    Ok(())
}

/// Re-links provider products from already-stored comparisons (no backfill)
/// and exits without opening a browser.
pub fn link_matches() -> anyhow::Result<()> {
    let store = connect()?;
    let summary = matching::link_matches(&store)?;
    println!(
        "Matched {} of {} provider products",
        summary.matched, summary.provider_products
    );
    println!("Done: {} provider products matched", summary.matched);
    Ok(())
}
