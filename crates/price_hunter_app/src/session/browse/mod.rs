//! Browse session: opens a real, user-controlled browser and polls it for
//! captures in the background, persisting each new grid to a JSON file and
//! to PocketBase.

mod detection;
mod lifecycle;
mod poll;
mod sink;

pub use lifecycle::browse;
