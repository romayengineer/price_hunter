//! Capture files: renders detections and writes them under `captures/<host>/`.
//! One reason to change: how captures are stored on disk.

#![deny(missing_docs)]

pub mod capture;
pub mod render;

pub use capture::write_capture;
pub use render::{
    build_capture_delta, build_delta_detection, capture_dir, container_class, count_of, render,
    rollback_seen, source_changed,
};
