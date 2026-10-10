//! CLI argument parsing: `argv` into [`Command`]. No I/O, no output —
//! the app crate owns dispatch and printing.

#![deny(missing_docs)]

mod command;
mod parse;

#[cfg(test)]
mod tests;

pub use command::Command;
pub use parse::{parse, wants_yes};
