//! PocketBase adapter: persists detections through the Record API.
//! One reason to change: how detections are stored in PocketBase.
//! Config loading lives in `price_hunter_config`; callers
//! inject a loaded [`price_hunter_config::Config`] via [`Store::connect_with`].

#![deny(missing_docs)]

pub mod store;

pub use store::Error;
pub use store::Store;
