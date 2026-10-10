use std::path::PathBuf;

use price_hunter_plan::{AutoScrapeOptions, StrategyKind};

use super::{Arity, Command, FLAGS, FlagSpec, Role, help_text, parse, wants_yes};

fn args(rest: &[&str]) -> Vec<String> {
    std::iter::once("pricehunter".to_string())
        .chain(rest.iter().map(|a| a.to_string()))
        .collect()
}

#[test]
fn no_args_browses_without_a_url() {
    assert_eq!(parse(&args(&[])), Command::Browse(None));
}

#[test]
fn bare_url_selects_browse() {
    assert_eq!(
        parse(&args(&["https://www.parfumerie.com.ar/fragancias"])),
        Command::Browse(Some("https://www.parfumerie.com.ar/fragancias".to_string()))
    );
}

#[test]
fn import_flags_take_the_following_value() {
    assert_eq!(
        parse(&args(&["-import-products", "products.csv"])),
        Command::ImportProducts(PathBuf::from("products.csv"))
    );
    assert_eq!(
        parse(&args(&["-import-brands", "brands.csv"])),
        Command::ImportBrands(PathBuf::from("brands.csv"))
    );
}

#[test]
fn export_flags_take_the_following_value() {
    assert_eq!(
        parse(&args(&["-export-matrix", "matrix.csv"])),
        Command::ExportMatrix(PathBuf::from("matrix.csv"))
    );
    assert_eq!(
        parse(&args(&["-export-products", "products.csv"])),
        Command::ExportProducts(PathBuf::from("products.csv"))
    );
    assert_eq!(
        parse(&args(&["-export-brands", "brands.csv"])),
        Command::ExportBrands(PathBuf::from("brands.csv"))
    );
}

#[test]
fn match_flags_dispatch_to_their_command() {
    assert_eq!(parse(&args(&["-match-products"])), Command::MatchProducts);
    assert_eq!(parse(&args(&["-link-matches"])), Command::LinkMatches);
    assert_eq!(parse(&args(&["-match-brands"])), Command::MatchBrands);
}

#[test]
fn report_flags_dispatch_to_their_command() {
    assert_eq!(
        parse(&args(&["-report-missing-brands"])),
        Command::ReportMissingBrands
    );
    assert_eq!(
        parse(&args(&["-delete-unbranded"])),
        Command::DeleteUnbranded
    );
    assert_eq!(
        parse(&args(&["-import-unmatched"])),
        Command::ImportUnmatched
    );
}

#[test]
fn server_and_version_flags_dispatch() {
    assert_eq!(parse(&args(&["-matrix-server"])), Command::MatrixServer);
    assert_eq!(parse(&args(&["-version"])), Command::Version);
}

#[test]
fn version_flag_wins_over_other_flags() {
    assert_eq!(
        parse(&args(&["-version", "-match-products"])),
        Command::Version
    );
    assert_eq!(
        parse(&args(&["-matrix-server", "-version"])),
        Command::Version
    );
    assert_eq!(
        parse(&args(&["-import-brands", "b.csv", "-version"])),
        Command::Version
    );
}

#[test]
fn delete_products_flag_parses_optional_path() {
    assert_eq!(
        parse(&args(&["-delete-products"])),
        Command::DeleteProducts(None)
    );
    assert_eq!(
        parse(&args(&["-delete-products", "products.csv"])),
        Command::DeleteProducts(Some(PathBuf::from("products.csv")))
    );
    assert_eq!(
        parse(&args(&["-delete-products", "-yes"])),
        Command::DeleteProducts(None)
    );
    assert_eq!(
        parse(&args(&["-delete-products", "products.csv", "-yes"])),
        Command::DeleteProducts(Some(PathBuf::from("products.csv")))
    );
}

#[test]
fn auto_scrape_flag_collects_url_and_modifiers() {
    assert_eq!(
        parse(&args(&["-auto-scrape", "https://example.com/list"])),
        Command::AutoScrape(AutoScrapeOptions {
            url: "https://example.com/list".to_string(),
            strategy: None,
            button: None,
            page_param: String::new(),
            headless: false,
            window_threshold: None,
        })
    );
    assert_eq!(
        parse(&args(&[
            "-auto-scrape",
            "https://example.com/list",
            "-strategy",
            "page",
            "-page-param",
            "pg",
            "-button",
            ".load-more",
            "-headless"
        ])),
        Command::AutoScrape(AutoScrapeOptions {
            url: "https://example.com/list".to_string(),
            strategy: Some(StrategyKind::Page),
            button: Some(".load-more".to_string()),
            page_param: "pg".to_string(),
            headless: true,
            window_threshold: None,
        })
    );
}

#[test]
fn flags_win_over_a_bare_url() {
    assert_eq!(
        parse(&args(&["-matrix-server", "https://example.com"])),
        Command::MatrixServer
    );
}

#[test]
fn yes_flag_does_not_select_a_command() {
    assert_eq!(
        parse(&args(&["-delete-unbranded", "-yes"])),
        Command::DeleteUnbranded
    );
}

#[test]
fn wants_yes_recognizes_yes_and_y() {
    assert!(wants_yes(&args(&["-delete-unbranded", "-yes"])));
    assert!(wants_yes(&args(&["-delete-unbranded", "-y"])));
    assert!(!wants_yes(&args(&["-delete-unbranded"])));
    assert!(!wants_yes(&args(&[])));
}

#[test]
fn help_flags_dispatch_to_help() {
    assert_eq!(parse(&args(&["--help"])), Command::Help);
    assert_eq!(parse(&args(&["-help"])), Command::Help);
    assert_eq!(parse(&args(&["-h"])), Command::Help);
}

#[test]
fn help_flag_wins_over_other_flags() {
    assert_eq!(parse(&args(&["-version", "--help"])), Command::Help);
    assert_eq!(parse(&args(&["--help", "-match-products"])), Command::Help);
    assert_eq!(
        parse(&args(&["-import-brands", "b.csv", "-h"])),
        Command::Help
    );
}

/// Rows that select a [`Command`] (the parser skips the rest).
fn command_specs() -> impl Iterator<Item = &'static FlagSpec> {
    FLAGS.iter().filter(|spec| spec.role == Role::Command)
}

/// Every spelling of one row: listed names plus the universal `--` form.
fn spellings_of(spec: &FlagSpec) -> Vec<String> {
    let mut spellings: Vec<String> = spec.names.iter().map(|name| name.to_string()).collect();
    if let Some(double) = double_dash_of(spec.names[0])
        && !spellings.contains(&double)
    {
        spellings.push(double);
    }
    spellings
}

/// The universal `--` spelling of a single-dash canonical name.
fn double_dash_of(canonical: &str) -> Option<String> {
    match canonical.strip_prefix('-') {
        Some(rest) if !rest.starts_with('-') => Some(format!("-{canonical}")),
        _ => None,
    }
}

/// Parses one probe invocation: the flag alone, or plus a dummy value.
fn parse_probe(spelling: &str, arity: Arity) -> Command {
    let rest = match arity {
        Arity::Switch => vec![spelling],
        _ => vec![spelling, "x"],
    };
    parse(&args(&rest))
}

#[test]
fn double_dash_spelling_parses_like_single_dash() {
    for spec in command_specs() {
        let expected = parse_probe(spec.names[0], spec.arity);
        for spelling in spellings_of(spec) {
            assert_eq!(
                parse_probe(&spelling, spec.arity),
                expected,
                "spelling mismatch for {spelling}"
            );
        }
    }
}

#[test]
fn spec_table_has_unique_names_and_matching_builders() {
    let mut seen = std::collections::HashSet::new();
    for spec in FLAGS {
        for name in spec.names {
            assert!(seen.insert(*name), "duplicate flag name {name}");
        }
        assert_eq!(
            spec.build.is_some(),
            spec.role == Role::Command,
            "build/role mismatch for {}",
            spec.names[0]
        );
    }
}

/// Usage labels show the canonical name only, so every extra alias must be
/// documented in its row's help text instead.
#[test]
fn extra_aliases_are_documented_in_help() {
    for spec in FLAGS.iter().filter(|spec| spec.names.len() > 1) {
        for alias in &spec.names[1..] {
            assert!(
                spec.help.contains(alias),
                "help for {} never mentions alias {alias}",
                spec.names[0]
            );
        }
    }
}

#[test]
fn help_lists_every_command_flag_with_aligned_descriptions() {
    let text = help_text();
    assert_lists_every_command_flag(&text);
    let columns = description_columns(&text);
    assert_eq!(columns.len(), 1, "description columns diverged: {columns:?}");
}

/// Every command-selecting flag must appear in the help output.
fn assert_lists_every_command_flag(text: &str) {
    for spec in command_specs() {
        assert!(
            text.contains(spec.names[0]),
            "help misses {}",
            spec.names[0]
        );
    }
}

/// The description-start column of every content line: inline descriptions
/// (after the label) and continuation lines (the whole trimmed line).
fn description_columns(text: &str) -> std::collections::HashSet<usize> {
    let mut columns = std::collections::HashSet::new();
    for line in text.lines() {
        if let Some(column) = description_column(line) {
            columns.insert(column);
        }
    }
    columns
}

/// The description-start column of one help line, or `None` for headers,
/// usage notes and blank lines.
fn description_column(line: &str) -> Option<usize> {
    let trimmed = line.trim();
    if trimmed.is_empty()
        || trimmed.ends_with(':')
        || trimmed.starts_with("Usage")
        || trimmed.starts_with("Every -flag")
    {
        return None;
    }
    let mut parts = trimmed.splitn(2, "  ");
    parts.next();
    match parts.next() {
        Some(description) => line.find(description.trim_start()),
        None => Some(line.len() - trimmed.len()),
    }
}

#[test]
fn help_text_mentions_every_flag() {
    let text = help_text();
    for flag in [
        "-import-products",
        "-import-brands",
        "-import-unmatched",
        "-export-matrix",
        "-export-products",
        "-export-brands",
        "-delete-products",
        "-match-products",
        "-link-matches",
        "-match-brands",
        "-report-missing-brands",
        "-delete-unbranded",
        "-matrix-server",
        "-auto-scrape",
        "-strategy",
        "-button",
        "-page-param",
        "-headless",
        "-window-threshold",
        "-version",
        "--help",
        "-yes",
    ] {
        assert!(text.contains(flag), "help text misses {flag}");
    }
}
#[test]
fn flag_precedence_follows_the_fixed_order() {
    assert_eq!(
        parse(&args(&["-match-products", "-import-brands", "b.csv"])),
        Command::ImportBrands(PathBuf::from("b.csv"))
    );
    assert_eq!(
        parse(&args(&[
            "-import-brands",
            "b.csv",
            "-import-products",
            "p.csv"
        ])),
        Command::ImportProducts(PathBuf::from("p.csv"))
    );
}
