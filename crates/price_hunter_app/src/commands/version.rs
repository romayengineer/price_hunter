//! Binary version command: prints the version with no side effects.

/// Prints the binary version and exits without side effects (no PocketBase,
/// no browser, no config writes).
pub fn print_version() -> anyhow::Result<()> {
    println!("pricehunter {}", env!("CARGO_PKG_VERSION"));
    Ok(())
}
