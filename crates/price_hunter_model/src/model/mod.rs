//! Domain entities shared across the application and infrastructure layers.
//! These are plain data types (no I/O); they get (de)serialized by the
//! PocketBase adapter and served over HTTP by the matrix server.

pub mod catalog;
pub mod delta;
pub mod detection;
pub mod match_;
pub mod matrix;
pub mod provider;

pub use catalog::{BrandRow, ProductInsert, ProductRow};
pub use delta::product_delta;
pub use detection::{Container, ContainerCandidate, Detection, Price, Product};
pub use match_::{MatchInsert, ProviderMatchRow};
pub use matrix::{Matrix, MatrixProvider, MatrixRow};
pub use provider::{ProviderProductRow, ProviderRow};
