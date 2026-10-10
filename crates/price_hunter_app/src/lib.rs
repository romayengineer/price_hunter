//! Binary orchestration: dispatches [`price_hunter_cli::Command`], connects
//! the store, and owns all user-facing output. Argument parsing lives in
//! `price_hunter_cli`; the application layer stays silent — progress flows
//! through [`reporter::StdoutReporter`] and results are printed in
//! [`commands`]. Interactive sessions (browse polling, auto-scrape driving)
//! live in [`session`]; the local UI server lives in `price_hunter_server`.

#![deny(missing_docs)]

pub mod commands;
pub mod prompt;
pub mod reporter;
pub mod session;

#[cfg(test)]
mod tests;

use anyhow::Context;
use price_hunter_cli::Command;
use price_hunter_config::Config;
use price_hunter_store::Store;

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
        Command::MatrixServer => matrix_server().await,
        Command::Version => print_version(),
        Command::AutoScrape(options) => session::auto_scrape(&options).await,
        Command::Browse(url) => session::browse(url).await,
    }
}

/// Connects to PocketBase, writing the config template first if needed.
pub(crate) fn connect() -> anyhow::Result<Store> {
    Config::ensure_template();
    Store::connect().context("cannot connect to PocketBase")
}

/// Prints the binary version and exits without side effects (no PocketBase,
/// no browser, no config writes).
fn print_version() -> anyhow::Result<()> {
    println!("pricehunter {}", env!("CARGO_PKG_VERSION"));
    Ok(())
}

/// Serves the product × provider price matrix on http://127.0.0.1:8091 and
/// keeps running until interrupted.
async fn matrix_server() -> anyhow::Result<()> {
    let store = connect()?;
    price_hunter_server::serve(store).await
}
