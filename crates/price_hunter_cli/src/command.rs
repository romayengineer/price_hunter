//! CLI commands: `argv` selects one [`Command`]. No I/O, no output —
//! the app crate owns dispatch and printing.

use std::path::PathBuf;

use price_hunter_plan::AutoScrapeOptions;

/// Every entry point of the binary.
#[derive(Debug, PartialEq)]
pub enum Command {
    /// `-import-products <csv>`
    ImportProducts(PathBuf),
    /// `-import-brands <csv>`
    ImportBrands(PathBuf),
    /// `-export-matrix <csv>`
    ExportMatrix(PathBuf),
    /// `-export-products <csv>`
    ExportProducts(PathBuf),
    /// `-export-brands <csv>`
    ExportBrands(PathBuf),
    /// `-delete-products [<csv>]`
    DeleteProducts(Option<PathBuf>),
    /// `-match-products`
    MatchProducts,
    /// `-link-matches`
    LinkMatches,
    /// `-match-brands`
    MatchBrands,
    /// `-report-missing-brands`
    ReportMissingBrands,
    /// `-delete-unbranded`
    DeleteUnbranded,
    /// `-import-unmatched`
    ImportUnmatched,
    /// `-matrix-server`
    MatrixServer,
    /// `-version`
    Version,
    /// `--help` (`-help`, `-h`)
    Help,
    /// `-auto-scrape <url> [...]`
    AutoScrape(AutoScrapeOptions),
    /// Default: open a browser, optionally at a URL, and poll for captures.
    Browse(Option<String>),
}
