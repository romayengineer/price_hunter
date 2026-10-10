//! Pure presenters for command output: format use-case summaries and rows
//! as display strings. No I/O, no store access — commands print the
//! returned text, which keeps layout changes out of orchestration code
//! and makes every line unit-testable.

use price_hunter_usecases::usecases::brands::{BrandMatchSummary, MissingBrandReport, MissingBrandRow};
use price_hunter_usecases::usecases::imports::ProposedProduct;
use price_hunter_usecases::usecases::matching::{LinkSummary, MatchSummary};

/// Formats the `-match-products` summary (stored/already-stored counts plus
/// the matched ratio line).
pub fn format_match_products(summary: &MatchSummary) -> String {
    let pct = price_hunter_usecases::reporter::progress_pct(
        summary.matched,
        summary.provider_products,
    )
    .unwrap_or(100.0);
    format!(
        "Stored {} new matches ({} already stored)\nMatched {} of {} provider products {pct:.2}%\nDone: {} provider products matched",
        summary.computed,
        summary.already_stored,
        summary.matched,
        summary.provider_products,
        summary.matched,
    )
}

/// Formats the `-link-matches` summary.
pub fn format_link_matches(summary: &LinkSummary) -> String {
    format!(
        "Matched {} of {} provider products\nDone: {} provider products matched",
        summary.matched, summary.provider_products, summary.matched,
    )
}

/// Formats the `-match-brands` summary.
pub fn format_brand_match(summary: &BrandMatchSummary) -> String {
    let matched = summary.matched_from_product + summary.matched_by_fuzzy;
    format!(
        "Brand-matched {matched} of {} provider products (product: {}, fuzzy: {}; {} updated)\nUnmatched (brand_id null): {}\nDone: brand matching complete",
        summary.provider_products,
        summary.matched_from_product,
        summary.matched_by_fuzzy,
        summary.updated,
        summary.unmatched,
    )
}

/// Formats the `-report-missing-brands` header line.
pub fn format_missing_brands_header(report: &MissingBrandReport) -> String {
    format!(
        "{} of {} matched provider products are missing the linked brand in their name",
        report.affected.len(),
        report.matched
    )
}

/// Formats one missing-brand row as a TSV line.
pub fn format_missing_brand_row(row: &MissingBrandRow) -> String {
    format!(
        "{}\t{}\t{}\t{}\t{}",
        row.provider_domain, row.name, row.brand, row.product_id, row.provider_product_id
    )
}

/// Formats one unmatched-product proposal for the interactive prompt.
pub fn format_proposal(index: usize, total: usize, proposal: &ProposedProduct) -> String {
    let brand = if proposal.brand.is_empty() {
        "?"
    } else {
        proposal.brand.as_str()
    };
    format!(
        "\n{}/{}  {} | {}\n      from: {}",
        index + 1,
        total,
        brand,
        proposal.product_name,
        proposal.source_name,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn match_products_summary_shows_counts_and_ratio() {
        let text = format_match_products(&MatchSummary {
            computed: 3,
            already_stored: 7,
            provider_products: 10,
            matched: 5,
            evaluated: 20,
            skipped: 80,
        });
        assert!(text.contains("Stored 3 new matches (7 already stored)"));
        assert!(text.contains("Matched 5 of 10 provider products 50.00%"));
    }

    #[test]
    fn proposal_uses_placeholder_for_missing_brand() {
        let proposal = ProposedProduct {
            provider_product_id: "pp-1".to_string(),
            source_name: "Cool EDT 100 ml".to_string(),
            brand: String::new(),
            product_name: "Cool EDT".to_string(),
            name: "Cool EDT".to_string(),
        };
        let text = format_proposal(0, 2, &proposal);
        assert!(text.contains("1/2  ? | Cool EDT"));
        assert!(text.contains("from: Cool EDT 100 ml"));
    }

    #[test]
    fn missing_brand_row_is_tsv() {
        let row = MissingBrandRow {
            provider_product_id: "pp-1".to_string(),
            provider_id: "prov-1".to_string(),
            provider_domain: "example.com".to_string(),
            name: "Cool EDT".to_string(),
            product_id: "prod-1".to_string(),
            brand: "Diesel".to_string(),
        };
        assert_eq!(
            format_missing_brand_row(&row),
            "example.com\tCool EDT\tDiesel\tprod-1\tpp-1"
        );
    }
}
