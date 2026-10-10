//! Help renderer: turns the spec table into `--help` output. Pure data
//! transformation, no I/O — the app crate owns printing it.

use crate::spec::{FLAGS, Group};

/// Help sections in display order. Rows render in spec-table order within
/// each section.
const SECTIONS: [(Group, &str); 5] = [
    (Group::ImportExport, "Import / export:"),
    (Group::Matching, "Matching / brands:"),
    (Group::Cleanup, "Cleanup:"),
    (Group::ServerMeta, "Server / meta:"),
    (Group::Global, "Global modifiers:"),
];

/// Description of the default browse mode (not a flag, so not a table row).
const BROWSE_LABEL: &str = "  [URL]";
const BROWSE_HELP: &str =
    "Open Chrome at URL (or blank) and auto-capture\nprice grids as they are detected";

/// Renders the full `--help` output from the spec table: one line per flag,
/// every description starting in the same computed column.
pub fn help_text() -> String {
    let labels: Vec<String> = FLAGS
        .iter()
        .map(|spec| {
            let indent = if spec.indented { "    " } else { "  " };
            format!("{indent}{}", spec.usage())
        })
        .collect();
    let width = labels
        .iter()
        .map(|label| label.len())
        .chain(std::iter::once(BROWSE_LABEL.len()))
        .max()
        .unwrap_or(0);
    let mut out = String::from(
        "Usage: pricehunter [COMMAND] [OPTIONS]\n\
         Every -flag also accepts a --flag spelling.\n\
         \n\
         Browse (default, no flag needed):\n",
    );
    push_row(&mut out, BROWSE_LABEL, width, BROWSE_HELP);
    for (group, header) in SECTIONS {
        out.push('\n');
        out.push_str(header);
        out.push('\n');
        for (spec, label) in FLAGS
            .iter()
            .zip(labels.iter())
            .filter(|(spec, _)| spec.group == group)
        {
            push_row(&mut out, label, width, spec.help);
        }
    }
    out
}

/// Appends one `label  description` row; `\n` in the description starts a
/// continuation line aligned with the description column.
fn push_row(out: &mut String, label: &str, width: usize, help: &str) {
    let pad = |out: &mut String, n: usize| {
        for _ in 0..n {
            out.push(' ');
        }
    };
    let mut lines = help.split('\n');
    out.push_str(label);
    pad(out, width - label.len() + 2);
    out.push_str(lines.next().unwrap_or(""));
    out.push('\n');
    for continuation in lines {
        pad(out, width + 2);
        out.push_str(continuation);
        out.push('\n');
    }
}
