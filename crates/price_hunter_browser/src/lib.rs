//! Browser session: Chrome launch with a persistent profile plus the
//! single-instance PID guard. One reason to change: how the browser
//! process is started / guarded.

#![deny(missing_docs)]

pub mod browser;
pub mod instance;

pub use browser::{launch, launch_with, profile_dir};
pub use instance::{InstanceGuard, pid_path};
