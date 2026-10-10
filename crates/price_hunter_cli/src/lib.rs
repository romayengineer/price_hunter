//! CLI argument parsing: `argv` into [`Command`]. No I/O, no output —
//! the app crate owns dispatch and printing.

#![deny(missing_docs)]

mod command;
mod help;
mod parse;
mod spec;

#[cfg(test)]
mod tests;

pub use command::Command;
pub use help::help_text;
pub use parse::{parse, wants_yes};
pub use spec::{Arity, Builder, FLAGS, FlagSpec, Group, Role};
