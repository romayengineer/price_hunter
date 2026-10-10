//! Shared per-page confirm-and-delete loop for bulk-delete commands.
//!
//! One reason to change: how confirmation pages are printed, confirmed and
//! deleted. Row selection stays in the use-cases, row-line layout in the
//! calling command (via `format_line`).

pub use price_hunter_usecases::usecases::prune::{DELETE_PAGE_SIZE, page_count};

/// Outcome of one [`run_delete_pages`] pass.
pub enum DeleteRun {
    /// Every page was confirmed (or `yes` skipped prompting).
    Completed(usize),
    /// The user aborted mid-run with `deleted` rows already removed.
    Aborted(usize),
}

/// Confirms and deletes `items` one page at a time. `format_line` renders one
/// row for the confirmation listing; `delete_one` removes it. Prints per-page
/// progress; the caller prints its own header and `Done` line.
pub fn run_delete_pages<T>(
    items: &[T],
    format_line: impl Fn(&T) -> String,
    delete_one: impl Fn(&T) -> anyhow::Result<()>,
    yes: bool,
) -> anyhow::Result<DeleteRun> {
    let pages = page_count(items.len());
    let mut deleted = 0usize;
    for (page_index, page) in items.chunks(DELETE_PAGE_SIZE).enumerate() {
        let lines: Vec<String> = page.iter().map(&format_line).collect();
        if !confirm_delete_page(&lines, page_index, pages, yes, deleted, items.len())? {
            return Ok(DeleteRun::Aborted(deleted));
        }
        for row in page {
            delete_one(row)?;
        }
        deleted += page.len();
        println!("Deleted {} rows (total {deleted})", page.len());
    }
    Ok(DeleteRun::Completed(deleted))
}

/// Prints one confirmation page and asks whether to delete it. `page_lines`
/// holds one pre-rendered line per row (without the leading index); the
/// index is added here. With `yes` set the page is accepted without
/// prompting. Returns whether the caller should delete the page.
pub fn confirm_delete_page(
    page_lines: &[String],
    page_index: usize,
    pages: usize,
    yes: bool,
    deleted: usize,
    total: usize,
) -> anyhow::Result<bool> {
    println!();
    if yes {
        println!(
            "Deleting page {}/{} ({} rows)",
            page_index + 1,
            pages,
            page_lines.len()
        );
        return Ok(true);
    }
    println!("Next page ({} rows):", page_lines.len());
    for (i, line) in page_lines.iter().enumerate() {
        println!("{}. {line}", i + 1);
    }
    if !crate::prompt::confirm(
        &format!("Delete these {} rows? [y/N]", page_lines.len()),
        false,
    )? {
        println!("Aborted ({deleted} of {total} deleted)");
        return Ok(false);
    }
    Ok(true)
}
