//! Export commands: matrix, products, and brands CSV files.

use std::path::Path;

use price_hunter_usecases::ports::{BrandCatalog, ProductCatalog};
use price_hunter_usecases::usecases::{export, matrix};

use super::export_sink::write_csv;
use crate::infra::connect;

/// Writes the product × provider price matrix (same table the matrix server
/// serves) to a CSV file and exits without opening a browser.
pub fn export_matrix(path: &Path) -> anyhow::Result<()> {
    let (store, _pb) = connect()?;
    let matrix = matrix::matrix(&store)?;
    let summary = format!(
        "Exported {} products × {} providers to {}",
        matrix.rows.len(),
        matrix.providers.len(),
        path.display()
    );
    write_csv(path, &export::matrix_to_csv(&matrix), &summary)
}

/// Writes the canonical products (`brand,product_name` columns) to a CSV
/// file and exits without opening a browser.
pub fn export_products(path: &Path) -> anyhow::Result<()> {
    let (store, _pb) = connect()?;
    let products = store.list_all_products()?;
    let summary = format!("Exported {} products to {}", products.len(), path.display());
    write_csv(path, &export::products_to_csv(&products), &summary)
}

/// Writes the canonical brands (single `brand` column) to a CSV file and
/// exits without opening a browser.
pub fn export_brands(path: &Path) -> anyhow::Result<()> {
    let (store, _pb) = connect()?;
    let brands = store.list_brands()?;
    let summary = format!("Exported {} brands to {}", brands.len(), path.display());
    write_csv(path, &export::brands_to_csv(&brands), &summary)
}
