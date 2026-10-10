//! Price Hunter: detects product price grids in arbitrary e-commerce HTML and
//! captures them.
//!
//! Layered layout: `price_hunter_domain` (pure types + use cases),
//! `price_hunter_core` (HTML detection traversal), `infrastructure` (adapters:
//! PocketBase, browser, HTTP server, files).

#![deny(missing_docs)]

pub mod infrastructure;

// Stable paths for the binary and tests.
pub use price_hunter_core::domain::detect;
pub use price_hunter_domain::usecases::export;
pub use crate::infrastructure::autoscrape;
pub use price_hunter_browser as browser;
pub use price_hunter_capture as capture;
pub use crate::infrastructure::config;
pub use price_hunter_browser as instance;
pub use crate::infrastructure::matrix_server;
pub use crate::infrastructure::store;
pub use crate::infrastructure::terminal;
