//! `argv` → [`Command`] parsing, driven by the [`FLAGS`](crate::spec::FLAGS)
//! table: the first matching [`Role::Command`](crate::spec::Role) row wins,
//! so table order is precedence. A bare URL (first non-`-` argument)
//! selects [`Command::Browse`].

use price_hunter_plan::{AutoScrapeOptions, StrategyKind};

use crate::command::Command;
use crate::spec::{Arity, FLAGS, FlagSpec, Role};

/// Parses the command line.
pub fn parse(args: &[String]) -> Command {
    let rest = &args[1..];
    for spec in FLAGS.iter().filter(|spec| spec.role == Role::Command) {
        if let Some(cmd) = match_spec(spec, rest) {
            return cmd;
        }
    }
    Command::Browse(rest.iter().find(|a| !a.starts_with('-')).cloned())
}

/// Tries one spec row: finds its flag, extracts the value per [`Arity`],
/// and builds the [`Command`]. Returns `None` when the flag is absent or
/// a required value is missing (scanning continues with the next row).
fn match_spec(spec: &FlagSpec, rest: &[String]) -> Option<Command> {
    let i = rest.iter().position(|a| spec.matches(a))?;
    let value = match spec.arity {
        Arity::Switch => None,
        Arity::RequiredValue => rest.get(i + 1).cloned(),
        Arity::OptionalValue => rest
            .get(i + 1)
            .filter(|next| !next.starts_with('-'))
            .cloned(),
    };
    if spec.arity == Arity::RequiredValue && value.is_none() {
        return None;
    }
    spec.build.map(|build| build(value, rest))
}

/// Collects the `-auto-scrape` sub-options from the argument list.
/// `pub(crate)` so the spec table's `-auto-scrape` builder can call it.
pub(crate) fn auto_scrape_options(rest: &[String], url: String) -> AutoScrapeOptions {
    AutoScrapeOptions {
        url,
        strategy: value_of(rest, "-strategy").map(parse_strategy_kind),
        button: value_of(rest, "-button"),
        page_param: value_of(rest, "-page-param").unwrap_or_default(),
        headless: present(rest, "-headless"),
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
    value_of(rest, "-window-threshold").and_then(|s| s.parse::<usize>().ok())
}

/// Whether the command line carries the global auto-accept switch (the
/// [`Role::GlobalSwitch`] row of the table).
pub fn wants_yes(args: &[String]) -> bool {
    args.iter().skip(1).any(|a| {
        FLAGS
            .iter()
            .any(|spec| spec.role == Role::GlobalSwitch && spec.matches(a))
    })
}

/// Looks up a table row by canonical name. Internal invariant: every
/// canonical name used here exists in [`FLAGS`].
fn spec_by(canonical: &str) -> &'static FlagSpec {
    FLAGS
        .iter()
        .find(|spec| spec.names[0] == canonical)
        .expect("spec table misses a canonical name used by the parser")
}

/// The argument following any spelling of `canonical`, or `None`.
fn value_of(rest: &[String], canonical: &str) -> Option<String> {
    let spec = spec_by(canonical);
    let i = rest.iter().position(|a| spec.matches(a))?;
    rest.get(i + 1).cloned()
}

/// Whether any spelling of `canonical` is present.
fn present(rest: &[String], canonical: &str) -> bool {
    let spec = spec_by(canonical);
    rest.iter().any(|a| spec.matches(a))
}
