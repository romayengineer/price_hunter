//! CSV file sink for export commands: writes pre-built CSV text to disk.
//!
//! One reason to change: how export bytes reach the filesystem. Table
//! shaping lives in the use-cases; the per-command summary line is passed
//! in by the caller.

use std::path::Path;

use anyhow::Context;

/// Writes `csv` to `path` and prints `summary` (already formatted by the
/// caller, e.g. row/column counts).
pub(crate) fn write_csv(path: &Path, csv: &str, summary: &str) -> anyhow::Result<()> {
    std::fs::write(path, csv).with_context(|| format!("could not write CSV to {path:?}"))?;
    println!("{summary}");
    Ok(())
}
