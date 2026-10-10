//! Shared pagination helpers for bulk-delete commands: page counting,
//! chunking, and per-page confirmation.

pub use price_hunter_usecases::usecases::prune::{DELETE_PAGE_SIZE, page_count};

/// Iterates `rows` in confirmation pages of [`DELETE_PAGE_SIZE`].
pub fn chunks<T>(rows: &[T]) -> std::slice::Chunks<'_, T> {
    rows.chunks(DELETE_PAGE_SIZE)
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
