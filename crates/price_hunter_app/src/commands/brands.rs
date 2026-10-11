//! Brand commands: assignment and missing-brand reporting.

use price_hunter_usecases::usecases::brands;

use super::present::{format_brand_match, format_missing_brand_row, format_missing_brands_header};
use crate::infra::connect;

/// Assigns a brand to every provider product (`provider_products.brand_id`,
/// from the linked product's brand or a fuzzy brand match) and exits without
/// opening a browser.
pub fn match_brands() -> anyhow::Result<()> {
    let (store, _pb) = connect()?;
    let summary = brands::match_brands(&store)?;
    println!("{}", format_brand_match(&summary));
    Ok(())
}

/// Lists provider products linked to a canonical product whose stored name is
/// missing that product's brand (a likely extractor bug) and exits.
pub fn report_missing_brands() -> anyhow::Result<()> {
    let (store, _pb) = connect()?;
    let report = brands::missing_brands(&store)?;
    println!("{}", format_missing_brands_header(&report));
    for row in &report.affected {
        println!("{}", format_missing_brand_row(row));
    }
    println!("Done: {} rows affected", report.affected.len());
    Ok(())
}
