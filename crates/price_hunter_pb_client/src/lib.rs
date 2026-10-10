//! Pooled PocketBase Record API transport over a single keep-alive connection.
//!
//! One reason to change: how HTTP reaches PocketBase (URLs, auth headers,
//! pagination, 404-tolerance, unique-violation detection, parallel fan-out).
//! Domain mapping and port orchestration stay in the store adapter and the
//! use-cases; this crate only moves bytes.

#![deny(missing_docs)]

pub mod auth;
pub mod client;
pub mod errors;
pub mod matches;

pub use auth::authenticate;
pub use client::{Page, PbClient};
pub use errors::is_unique_violation;
pub use matches::{ParallelMatchLoader, fetch_pp_matches};
