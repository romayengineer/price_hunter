//! Binary orchestration: dispatches [`price_hunter_cli::Command`]. Argument
//! parsing lives in `price_hunter_cli`; infrastructure wiring in [`infra`];
//! all user-facing output in [`commands`]. Interactive sessions (browse
//! polling, auto-scrape driving) live in [`session`]; the local UI server in
//! `price_hunter_server`.
//!
//! One reason to change: which command maps to which entry point.

#![deny(missing_docs)]

pub mod commands;
pub mod infra;
pub mod prompt;
pub mod reporter;
pub mod session;

#[cfg(test)]
mod tests;

use price_hunter_cli::Command;

/// Dispatches `command` and reports its result on stdout. `yes` auto-accepts
/// any confirmation prompt the command would otherwise ask interactively.
pub async fn run(command: Command, yes: bool) -> anyhow::Result<()> {
    match command {
        Command::ImportProducts(path) => commands::import_products(&path),
        Command::ImportBrands(path) => commands::import_brands(&path),
        Command::ExportMatrix(path) => commands::export_matrix(&path),
        Command::ExportProducts(path) => commands::export_products(&path),
        Command::ExportBrands(path) => commands::export_brands(&path),
        Command::DeleteProducts(path) => commands::delete_products(path, yes),
        Command::MatchProducts => commands::match_products(),
        Command::LinkMatches => commands::link_matches(),
        Command::MatchBrands => commands::match_brands(),
        Command::ReportMissingBrands => commands::report_missing_brands(),
        Command::DeleteUnbranded => commands::delete_unbranded(yes),
        Command::ImportUnmatched => commands::import_unmatched(yes),
        Command::MatrixServer => commands::matrix_server().await,
        Command::Version => commands::print_version(),
        Command::Help => commands::print_help(),
        Command::AutoScrape(options) => session::auto_scrape(&options).await,
        Command::Browse(url) => session::browse(url).await,
    }
}
