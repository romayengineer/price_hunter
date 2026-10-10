//! Flag specification table: every flag's names, arity, help text and
//! [`Command`] constructor in one row. The parser (`parse`) and the help
//! renderer (`help_text`) both read this table, so adding a flag is adding
//! one row — help and parsing cannot drift apart.
//!
//! Table order is parse precedence: the first matching row wins.

use std::path::PathBuf;

use crate::command::Command;

/// Whether a flag takes a value after it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Arity {
    /// Bare switch (`-match-products`).
    Switch,
    /// Requires the next argument (`-import-brands <csv>`). A missing value
    /// means the row does not match and scanning continues.
    RequiredValue,
    /// Takes the next argument unless it looks like another flag
    /// (`-delete-products [<csv>]`).
    OptionalValue,
}

/// What a flag does to command selection.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    /// Selects a [`Command`] when present.
    Command,
    /// Refines `-auto-scrape`; never selects a command on its own.
    SubOption,
    /// Global switch (`-yes`); never selects a command on its own.
    GlobalSwitch,
}

/// Help section a flag is rendered under.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Group {
    /// Canonical product / brand imports and exports.
    ImportExport,
    /// Product / brand matching and linking.
    Matching,
    /// Row deletion.
    Cleanup,
    /// Server, scraping and meta commands.
    ServerMeta,
    /// Modifiers that apply to any command.
    Global,
}

/// Builds the [`Command`] for one flag row: the extracted value (`None`
/// for switches) plus the full post-binary argument list for context
/// (used by `-auto-scrape` to collect its sub-options).
pub type Builder = fn(Option<String>, &[String]) -> Command;

/// One flag, fully described. `names[0]` is canonical; the parser also
/// accepts a `--` spelling of any single-dash canonical name.
#[derive(Debug, Clone, Copy)]
pub struct FlagSpec {
    /// All accepted spellings, canonical first
    /// (e.g. `&["-yes", "-y"]`, `&["--help", "-help", "-h"]`).
    pub names: &'static [&'static str],
    /// Whether the flag takes a value.
    pub arity: Arity,
    /// Value placeholder shown in help (`"<csv>"`, `"[<csv>]"`, `""`).
    pub value: &'static str,
    /// What the flag does to command selection.
    pub role: Role,
    /// Help section.
    pub group: Group,
    /// Render indented (sub-options of another flag).
    pub indented: bool,
    /// One-line description; `\n` starts a continuation line aligned with
    /// the description column.
    pub help: &'static str,
    /// Builds the [`Command`]. Receives the extracted value (`None` for
    /// switches) plus the full post-binary argument list for context
    /// (used by `-auto-scrape` to collect its sub-options). Only [`Role::Command`]
    /// rows carry one; the parser never calls `build` on other roles.
    pub build: Option<Builder>,
}

impl FlagSpec {
    /// Whether `arg` invokes this flag: any listed name, or the universal
    /// `--` spelling of a single-dash canonical name.
    pub fn matches(&self, arg: &str) -> bool {
        if self.names.contains(&arg) {
            return true;
        }
        match self.names[0].strip_prefix('-') {
            Some(rest) if !rest.starts_with('-') => arg.strip_prefix("--") == Some(rest),
            _ => false,
        }
    }

    /// The usage label rendered in help: canonical name plus value
    /// placeholder (`-import-brands <csv>`). Extra aliases are documented
    /// in the row's [`FlagSpec::help`] text so one long alias cannot widen
    /// the description column for every other row.
    pub fn usage(&self) -> String {
        if self.value.is_empty() {
            self.names[0].to_string()
        } else {
            format!("{} {}", self.names[0], self.value)
        }
    }
}

fn import_products(value: Option<String>, _: &[String]) -> Command {
    Command::ImportProducts(PathBuf::from(value.unwrap_or_default()))
}

fn import_brands(value: Option<String>, _: &[String]) -> Command {
    Command::ImportBrands(PathBuf::from(value.unwrap_or_default()))
}

fn export_matrix(value: Option<String>, _: &[String]) -> Command {
    Command::ExportMatrix(PathBuf::from(value.unwrap_or_default()))
}

fn export_products(value: Option<String>, _: &[String]) -> Command {
    Command::ExportProducts(PathBuf::from(value.unwrap_or_default()))
}

fn export_brands(value: Option<String>, _: &[String]) -> Command {
    Command::ExportBrands(PathBuf::from(value.unwrap_or_default()))
}

fn delete_products(value: Option<String>, _: &[String]) -> Command {
    Command::DeleteProducts(value.map(PathBuf::from))
}

fn match_products(_: Option<String>, _: &[String]) -> Command {
    Command::MatchProducts
}

fn link_matches(_: Option<String>, _: &[String]) -> Command {
    Command::LinkMatches
}

fn match_brands(_: Option<String>, _: &[String]) -> Command {
    Command::MatchBrands
}

fn report_missing_brands(_: Option<String>, _: &[String]) -> Command {
    Command::ReportMissingBrands
}

fn delete_unbranded(_: Option<String>, _: &[String]) -> Command {
    Command::DeleteUnbranded
}

fn import_unmatched(_: Option<String>, _: &[String]) -> Command {
    Command::ImportUnmatched
}

fn matrix_server(_: Option<String>, _: &[String]) -> Command {
    Command::MatrixServer
}

fn version(_: Option<String>, _: &[String]) -> Command {
    Command::Version
}

fn help(_: Option<String>, _: &[String]) -> Command {
    Command::Help
}

fn auto_scrape(value: Option<String>, rest: &[String]) -> Command {
    Command::AutoScrape(crate::parse::auto_scrape_options(
        rest,
        value.unwrap_or_default(),
    ))
}

/// Every flag the binary accepts, in precedence order.
pub static FLAGS: &[FlagSpec] = &[
    FlagSpec {
        names: &["--help", "-help", "-h"],
        arity: Arity::Switch,
        value: "",
        role: Role::Command,
        group: Group::ServerMeta,
        indented: false,
        help: "Show this help and exit (aliases: -help, -h)",
        build: Some(help),
    },
    FlagSpec {
        names: &["-version"],
        arity: Arity::Switch,
        value: "",
        role: Role::Command,
        group: Group::ServerMeta,
        indented: false,
        help: "Print version and exit",
        build: Some(version),
    },
    FlagSpec {
        names: &["-import-products"],
        arity: Arity::RequiredValue,
        value: "<csv>",
        role: Role::Command,
        group: Group::ImportExport,
        indented: false,
        help: "Import canonical products (brand,product_name rows)",
        build: Some(import_products),
    },
    FlagSpec {
        names: &["-import-brands"],
        arity: Arity::RequiredValue,
        value: "<csv>",
        role: Role::Command,
        group: Group::ImportExport,
        indented: false,
        help: "Import canonical brand list (single name column)",
        build: Some(import_brands),
    },
    FlagSpec {
        names: &["-import-unmatched"],
        arity: Arity::Switch,
        value: "",
        role: Role::Command,
        group: Group::ImportExport,
        indented: false,
        help: "Propose canonical products from unmatched provider\nproducts, confirming each with y/N",
        build: Some(import_unmatched),
    },
    FlagSpec {
        names: &["-export-matrix"],
        arity: Arity::RequiredValue,
        value: "<csv>",
        role: Role::Command,
        group: Group::ImportExport,
        indented: false,
        help: "Write product x provider price matrix to CSV",
        build: Some(export_matrix),
    },
    FlagSpec {
        names: &["-export-products"],
        arity: Arity::RequiredValue,
        value: "<csv>",
        role: Role::Command,
        group: Group::ImportExport,
        indented: false,
        help: "Write canonical products table to CSV",
        build: Some(export_products),
    },
    FlagSpec {
        names: &["-export-brands"],
        arity: Arity::RequiredValue,
        value: "<csv>",
        role: Role::Command,
        group: Group::ImportExport,
        indented: false,
        help: "Write canonical brand table to CSV",
        build: Some(export_brands),
    },
    FlagSpec {
        names: &["-delete-products"],
        arity: Arity::OptionalValue,
        value: "[<csv>]",
        role: Role::Command,
        group: Group::Cleanup,
        indented: false,
        help: "Delete canonical products (all, or ids from CSV)",
        build: Some(delete_products),
    },
    FlagSpec {
        names: &["-match-products"],
        arity: Arity::Switch,
        value: "",
        role: Role::Command,
        group: Group::Matching,
        indented: false,
        help: "Score provider x canonical pairs (>= 0.6 stored)\nand link provider products",
        build: Some(match_products),
    },
    FlagSpec {
        names: &["-link-matches"],
        arity: Arity::Switch,
        value: "",
        role: Role::Command,
        group: Group::Matching,
        indented: false,
        help: "Re-link from already-stored scores (no backfill)",
        build: Some(link_matches),
    },
    FlagSpec {
        names: &["-match-brands"],
        arity: Arity::Switch,
        value: "",
        role: Role::Command,
        group: Group::Matching,
        indented: false,
        help: "Assign brand_id to every provider product",
        build: Some(match_brands),
    },
    FlagSpec {
        names: &["-report-missing-brands"],
        arity: Arity::Switch,
        value: "",
        role: Role::Command,
        group: Group::Matching,
        indented: false,
        help: "List linked products whose name lacks the brand",
        build: Some(report_missing_brands),
    },
    FlagSpec {
        names: &["-delete-unbranded"],
        arity: Arity::Switch,
        value: "",
        role: Role::Command,
        group: Group::Cleanup,
        indented: false,
        help: "Delete provider products with no known brand,\nconfirming per page of 50",
        build: Some(delete_unbranded),
    },
    FlagSpec {
        names: &["-matrix-server"],
        arity: Arity::Switch,
        value: "",
        role: Role::Command,
        group: Group::ServerMeta,
        indented: false,
        help: "Serve GET /matrix on 127.0.0.1:8091 for the UI",
        build: Some(matrix_server),
    },
    FlagSpec {
        names: &["-auto-scrape"],
        arity: Arity::RequiredValue,
        value: "<url>",
        role: Role::Command,
        group: Group::ServerMeta,
        indented: false,
        help: "Scrape a listing page until the count stops growing,\nsaving incrementally",
        build: Some(auto_scrape),
    },
    FlagSpec {
        names: &["-strategy"],
        arity: Arity::RequiredValue,
        value: "<kind>",
        role: Role::SubOption,
        group: Group::ServerMeta,
        indented: true,
        help: "scroll-click (default) | infinite | page",
        build: None,
    },
    FlagSpec {
        names: &["-button"],
        arity: Arity::RequiredValue,
        value: "<css>",
        role: Role::SubOption,
        group: Group::ServerMeta,
        indented: true,
        help: "Load-more button selector (scroll-click)",
        build: None,
    },
    FlagSpec {
        names: &["-page-param"],
        arity: Arity::RequiredValue,
        value: "<name>",
        role: Role::SubOption,
        group: Group::ServerMeta,
        indented: true,
        help: "Pagination query param (default: page)",
        build: None,
    },
    FlagSpec {
        names: &["-headless"],
        arity: Arity::Switch,
        value: "",
        role: Role::SubOption,
        group: Group::ServerMeta,
        indented: true,
        help: "Run Chrome without a visible window",
        build: None,
    },
    FlagSpec {
        names: &["-window-threshold", "-window"],
        arity: Arity::RequiredValue,
        value: "<N>",
        role: Role::SubOption,
        group: Group::ServerMeta,
        indented: true,
        help: "Reload ?page=N URL once count reaches N (alias: -window;\n0 disables)",
        build: None,
    },
    FlagSpec {
        names: &["-yes", "-y"],
        arity: Arity::Switch,
        value: "",
        role: Role::GlobalSwitch,
        group: Group::Global,
        indented: false,
        help: "Auto-accept confirmation prompts (alias: -y)",
        build: None,
    },
];
