//! Help command: prints the flag list with no side effects.

/// Prints the CLI help and exits without side effects (no PocketBase,
/// no browser, no config writes).
pub fn print_help() -> anyhow::Result<()> {
    println!("{}", price_hunter_cli::help_text());
    Ok(())
}
