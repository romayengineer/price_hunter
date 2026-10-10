//! Export commands: matrix, products, and brands CSV files.

use std::path::PathBuf;

use anyhow::Context;
use price_hunter_usecases::ports::{BrandCatalog, ProductCatalog};
use price_hunter_usecases::usecases::{export, matrix};

use crate::connect;

/// Writes the product × provider price matrix (same table the matrix server
/// serves) to a CSV file and exits without opening a browser.
pub fn export_matrix(path: &PathBuf) -> anyhow::Result<()> {
    let store = connect()?;
    let matrix = matrix::matrix(&store)?;
    let csv = export::matrix_to_csv(&matrix);
    std::fs::write(path, csv).with_context(|| format!("could not write CSV to {path:?}"))?;
    println!(
        "Exported {} products × {} providers to {}",
        matrix.rows.len(),
        matrix.providers.len(),
        path.display()
    );
    Ok(())
}

/// Writes the canonical products (`brand,product_name` columns) to a CSV
/// file and exits without opening a browser.
pub fn export_products(path: &PathBuf) -> anyhow::Result<()> {
    let store = connect()?;
    let products = store.list_all_products()?;
    let csv = export::products_to_csv(&products);
    std::fs::write(path, csv).with_context(|| format!("could not write CSV to {path:?}"))?;
    println!("Exported {} products to {}", products.len(), path.display());
    Ok(())
}

/// Writes the canonical brands (single `brand` column) to a CSV file and
/// exits without opening a browser.
pub fn export_brands(path: &PathBuf) -> anyhow::Result<()> {
    let store = connect()?;
    let brands = store.list_brands()?;
    let csv = export::brands_to_csv(&brands);
    std::fs::write(path, csv).with_context(|| format!("could not write CSV to {path:?}"))?;
    println!("Exported {} brands to {}", brands.len(), path.display());
    Ok(())
}
