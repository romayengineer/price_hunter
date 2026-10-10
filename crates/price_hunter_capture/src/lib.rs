//! Capture files: writes detections under `captures/<host>/`.
//! Rendering and path logic live in `price_hunter_domain::capture`;
//! this crate owns the filesystem.

#![deny(missing_docs)]

pub mod capture;

pub use capture::write_capture;
