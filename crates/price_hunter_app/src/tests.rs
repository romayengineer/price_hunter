//! Composition-root tests: dispatch without side effects and prompt helpers
//! in non-interactive mode.

use price_hunter_cli::Command;

use super::run;
use crate::prompt::{confirm, confirm_key};

#[tokio::test]
async fn version_runs_without_side_effects() {
    assert!(run(Command::Version, false).await.is_ok());
}

#[tokio::test]
async fn help_runs_without_side_effects() {
    assert!(run(Command::Help, false).await.is_ok());
}

#[test]
fn confirm_with_yes_returns_true_without_reading_stdin() {
    assert!(confirm("Delete these rows? [y/N]", true).unwrap());
    assert!(confirm_key("Insert as canonical product? (y/N)", true).unwrap());
}
