//! Brand commands: assignment and missing-brand reporting.

use price_hunter_usecases::usecases::brands;

use crate::connect;

/// Assigns a brand to every provider product (`provider_products.brand_id`,
/// from the linked product's brand or a fuzzy brand match) and exits without
/// opening a browser.
pub fn match_brands() -> anyhow::Result<()> {
    let store = connect()?;
    let summary = brands::match_brands(&store)?;
    let matched = summary.matched_from_product + summary.matched_by_fuzzy;
    println!(
        "Brand-matched {matched} of {} provider products (product: {}, fuzzy: {}; {} updated)",
        summary.provider_products,
        summary.matched_from_product,
        summary.matched_by_fuzzy,
        summary.updated
    );
    println!("Unmatched (brand_id null): {}", summary.unmatched);
    println!("Done: brand matching complete");
    Ok(())
}

/// Lists provider products linked to a canonical product whose stored name is
/// missing that product's brand (a likely extractor bug) and exits.
pub fn report_missing_brands() -> anyhow::Result<()> {
    let store = connect()?;
    let report = brands::missing_brands(&store)?;
    println!(
        "{} of {} matched provider products are missing the linked brand in their name",
        report.affected.len(),
        report.matched
    );
    for row in &report.affected {
        println!(
            "{}\t{}\t{}\t{}\t{}",
            row.provider_domain, row.name, row.brand, row.product_id, row.provider_product_id
        );
    }
    println!("Done: {} rows affected", report.affected.len());
    Ok(())
}
