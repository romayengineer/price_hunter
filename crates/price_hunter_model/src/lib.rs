//! Domain entities shared across the application and infrastructure layers.
//! Plain data types (no I/O); (de)serialized by the PocketBase adapter and
//! served over HTTP by the matrix server.
//!
//! One reason to change: the shape of domain records.

#![deny(missing_docs)]

pub mod error;
pub mod model;
pub mod time;

pub use error::PriceStoreError;
pub use model::{
    BrandRow, Container, ContainerCandidate, Detection, MatchInsert, Matrix, MatrixProvider,
    MatrixRow, Price, Product, ProductInsert, ProductRow, ProviderMatchRow, ProviderProductRow,
    ProviderRow, product_delta,
};
pub use time::{iso8601, now_secs};
