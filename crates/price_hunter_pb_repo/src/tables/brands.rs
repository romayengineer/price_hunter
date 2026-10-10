//! `brand` table shapes.

#![deny(missing_docs)]

use serde::Serialize;

/// Payload for the `brand` collection.
#[derive(Serialize, Clone)]
pub struct BrandPayload {
    /// Brand name.
    pub name: String,
}
