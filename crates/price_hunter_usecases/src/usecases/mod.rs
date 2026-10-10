//! Application use cases composing domain logic with the focused ports in
//! [`crate::ports`]. Nothing here touches I/O directly — all persistence
//! goes through the injected port.

pub mod brands;
pub mod export;
pub mod imports;
pub mod matching;
pub mod matrix;
pub mod prune;
