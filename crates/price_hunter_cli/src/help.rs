//! Help text: one line per flag. Pure data, no I/O — the app crate owns
//! printing it.

/// The full `--help` output (single source of truth for the flag list).
pub fn help_text() -> &'static str {
    "Usage: pricehunter [COMMAND] [OPTIONS]\n\
    \n\
    Browse (default, no flag needed):\n\
    \x20 [URL]                          Open Chrome at URL (or blank) and auto-capture\n\
    \x20                                price grids as they are detected\n\
    \n\
    Import / export:\n\
    \x20 -import-products <csv>         Import canonical products (brand,product_name rows)\n\
    \x20 -import-brands <csv>           Import canonical brand list (single name column)\n\
    \x20 -import-unmatched              Propose canonical products from unmatched provider\n\
    \x20                                products, confirming each with y/N\n\
    \x20 -export-matrix <csv>           Write product x provider price matrix to CSV\n\
    \x20 -export-products <csv>         Write canonical products table to CSV\n\
    \x20 -export-brands <csv>           Write canonical brand table to CSV\n\
    \n\
    Matching / brands:\n\
    \x20 -match-products                Score provider x canonical pairs (>= 0.6 stored)\n\
    \x20                                and link provider products\n\
    \x20 -link-matches                  Re-link from already-stored scores (no backfill)\n\
    \x20 -match-brands                  Assign brand_id to every provider product\n\
    \x20 -report-missing-brands         List linked products whose name lacks the brand\n\
    \n\
    Cleanup:\n\
    \x20 -delete-products [<csv>]       Delete canonical products (all, or ids from CSV)\n\
    \x20 -delete-unbranded              Delete provider products with no known brand,\n\
    \x20                                confirming per page of 50\n\
    \n\
    Server / meta:\n\
    \x20 -matrix-server                 Serve GET /matrix on 127.0.0.1:8091 for the UI\n\
    \x20 -auto-scrape <url>             Scrape a listing page until the count stops growing,\n\
    \x20                                saving incrementally\n\
    \x20   -strategy <kind>             scroll-click (default) | infinite | page\n\
    \x20   -button <css>                Load-more button selector (scroll-click)\n\
    \x20   -page-param <name>           Pagination query param (default: page)\n\
    \x20   -headless                    Run Chrome without a visible window\n\
    \x20   -window-threshold <N>        Reload ?page=N URL once count reaches N\n\
    \x20                                (alias: -window; 0 disables)\n\
    \x20 -version                       Print version and exit\n\
    \x20 --help, -help, -h              Show this help and exit\n\
    \n\
    Global modifiers:\n\
    \x20 -yes, -y                       Auto-accept confirmation prompts\n"
}
