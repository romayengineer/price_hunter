//! Single-instance guard backed by a PID file.
//!
//! The binary launches a persistent Chrome session keyed on the project's
//! `profiles/chrome` dir, so a second `cargo run` while one is already open
//! fails ("Chrome instance exited") because the profile is locked. To avoid
//! that, the browser session takes a single-instance lock: the PID file at
//! `~/.config/price_hunter/price_hunter.pid` records the live process, and a
//! new run kills the previous one (plus any orphaned Chrome/chromedriver)
//! before launching its own browser.

pub mod lock;
pub mod process;
pub mod reap;

pub use lock::{InstanceGuard, pid_path};
