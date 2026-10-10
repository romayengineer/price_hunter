//! PocketBase adapter: persists detections through the Record API.
//! One reason to change: how detections are stored in PocketBase.
//! Config loading lives here too (only the store needs it); callers
//! inject a loaded [`config::Config`] via [`Store::connect_with`].

#![deny(missing_docs)]

pub mod config;
pub mod store;

pub use store::Error;
pub use store::Store;
