//! `argv` → [`Command`] parsing. One small function per flag group so
//! no single function needs an `#[allow(cognitive_complexity)]`.

use std::path::PathBuf;

use price_hunter_plan::{AutoScrapeOptions, StrategyKind};

use crate::command::Command;

/// Parses the command line. Flag precedence matches the historical fixed
/// order; a bare URL (first non-`-` argument) selects [`Command::Browse`].
pub fn parse(args: &[String]) -> Command {
    let rest = &args[1..];
    if let Some(cmd) = parse_help(rest) {
        return cmd;
    }
    if let Some(cmd) = parse_version(rest) {
        return cmd;
    }
    if let Some(cmd) = parse_import_export(rest) {
        return cmd;
    }
    if let Some(cmd) = parse_maintenance(rest) {
        return cmd;
    }
    if let Some(cmd) = parse_auto_scrape(rest) {
        return cmd;
    }
    Command::Browse(rest.iter().find(|a| !a.starts_with('-')).cloned())
}

fn parse_help(rest: &[String]) -> Option<Command> {
    rest.iter()
        .any(|a| a == "--help" || a == "-help" || a == "-h")
        .then_some(Command::Help)
}

fn parse_version(rest: &[String]) -> Option<Command> {
    rest.iter()
        .any(|a| a == "-version")
        .then_some(Command::Version)
}

fn parse_import_export(rest: &[String]) -> Option<Command> {
    if let Some(path) = arg_after(rest, "-import-products") {
        return Some(Command::ImportProducts(path));
    }
    if let Some(path) = arg_after(rest, "-import-brands") {
        return Some(Command::ImportBrands(path));
    }
    if let Some(path) = arg_after(rest, "-export-matrix") {
        return Some(Command::ExportMatrix(path));
    }
    if let Some(path) = arg_after(rest, "-export-products") {
        return Some(Command::ExportProducts(path));
    }
    if let Some(path) = arg_after(rest, "-export-brands") {
        return Some(Command::ExportBrands(path));
    }
    None
}

fn parse_maintenance(rest: &[String]) -> Option<Command> {
    if rest.iter().any(|a| a == "-delete-products") {
        return Some(Command::DeleteProducts(arg_after_optional(
            rest,
            "-delete-products",
        )));
    }
    for (flag, cmd) in [
        ("-match-products", Command::MatchProducts),
        ("-link-matches", Command::LinkMatches),
        ("-match-brands", Command::MatchBrands),
        ("-report-missing-brands", Command::ReportMissingBrands),
        ("-delete-unbranded", Command::DeleteUnbranded),
        ("-import-unmatched", Command::ImportUnmatched),
        ("-matrix-server", Command::MatrixServer),
    ] {
        if rest.iter().any(|a| a == flag) {
            return Some(cmd);
        }
    }
    None
}

fn parse_auto_scrape(rest: &[String]) -> Option<Command> {
    let url = arg_after_string(rest, "-auto-scrape")?;
    Some(Command::AutoScrape(parse_auto_scrape_options(rest, url)))
}

/// Collects the `-auto-scrape` modifier flags into [`AutoScrapeOptions`].
fn parse_auto_scrape_options(rest: &[String], url: String) -> AutoScrapeOptions {
    AutoScrapeOptions {
        url,
        strategy: arg_after_string(rest, "-strategy").map(parse_strategy_kind),
        button: arg_after_string(rest, "-button"),
        page_param: arg_after_string(rest, "-page-param").unwrap_or_default(),
        headless: rest.iter().any(|a| a == "-headless"),
        window_threshold: parse_window_threshold(rest),
    }
}

fn parse_strategy_kind(s: String) -> StrategyKind {
    match s.to_ascii_lowercase().as_str() {
        "scroll-click" | "scroll_click" | "scrollclick" => StrategyKind::ScrollClick,
        "infinite" | "infinite-scroll" | "scroll" => StrategyKind::InfiniteScroll,
        "page" | "pagination" => StrategyKind::Page,
        _ => StrategyKind::ScrollClick,
    }
}

fn parse_window_threshold(rest: &[String]) -> Option<usize> {
    arg_after_string(rest, "-window-threshold")
        .or_else(|| arg_after_string(rest, "-window"))
        .and_then(|s| s.parse::<usize>().ok())
}

/// Whether the command line carries a global auto-accept flag (`-yes`/`-y`).
pub fn wants_yes(args: &[String]) -> bool {
    args.iter().skip(1).any(|a| a == "-yes" || a == "-y")
}

fn arg_after(rest: &[String], flag: &str) -> Option<PathBuf> {
    let i = rest.iter().position(|a| a == flag)?;
    rest.get(i + 1).cloned().map(PathBuf::from)
}

fn arg_after_string(rest: &[String], flag: &str) -> Option<String> {
    let i = rest.iter().position(|a| a == flag)?;
    rest.get(i + 1).cloned()
}

fn arg_after_optional(rest: &[String], flag: &str) -> Option<PathBuf> {
    let i = rest.iter().position(|a| a == flag)?;
    let next = rest.get(i + 1)?;
    if next.starts_with('-') {
        None
    } else {
        Some(PathBuf::from(next))
    }
}
