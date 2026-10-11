//! Match commands: fuzzy product matching and link refresh.

use price_hunter_usecases::usecases::matching;

use super::present::{format_link_matches, format_match_products};
use crate::infra::connect;
use crate::reporter::StdoutReporter;

/// Runs the fuzzy matcher against the `products` and `provider_products`
/// tables and exits without opening a browser.
pub fn match_products() -> anyhow::Result<()> {
    let (store, _pb) = connect()?;
    let summary = matching::match_products(&store, &mut StdoutReporter::new())?;
    println!("{}", format_match_products(&summary));
    Ok(())
}

/// Re-links provider products from already-stored comparisons (no backfill)
/// and exits without opening a browser.
pub fn link_matches() -> anyhow::Result<()> {
    let (store, _pb) = connect()?;
    let summary = matching::link_matches(&store)?;
    println!("{}", format_link_matches(&summary));
    Ok(())
}
