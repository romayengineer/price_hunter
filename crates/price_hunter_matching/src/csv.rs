//! Single-column / two-column CSV cell parsers for brand and product
//! imports. Pure string mapping (no file I/O, no `csv` crate): the file loop
//! stays in the infrastructure adapter, promotion logic in the use-cases.

use crate::candidate::full_name;

/// Whether a (trimmed) brand cell is the `name` header row or blank, and so
/// should be skipped instead of imported as a brand.
pub fn brand_row_is_header_or_empty(name: &str) -> bool {
    name.is_empty() || name.eq_ignore_ascii_case("name")
}

/// Parses one `brand,product_name` CSV row (already trimmed by the caller
/// contract): `None` when `product_name` is empty and the row must be skipped.
pub fn parse_product_key(brand_cell: &str, product_name_cell: &str) -> Option<(String, String)> {
    let brand = brand_cell.trim().to_string();
    let product_name = product_name_cell.trim().to_string();
    if product_name.is_empty() {
        return None;
    }
    Some((brand, product_name))
}

/// Parses one `brand,product_name` CSV row into `(brand, product_name,
/// full_name)`: `None` when `product_name` is empty. `full_name` joins brand
/// and product name for the `products.name` display column.
pub fn parse_product_row(
    brand_cell: &str,
    product_name_cell: &str,
) -> Option<(String, String, String)> {
    let (brand, product_name) = parse_product_key(brand_cell, product_name_cell)?;
    let full = full_name(&brand, &product_name);
    Some((brand, product_name, full))
}

/// Parses one single-column brand CSV cell: `None` for the `name` header row,
/// blank rows and duplicates are handled by the caller.
pub fn parse_brand_row(name_cell: &str) -> Option<String> {
    let name = name_cell.trim();
    if brand_row_is_header_or_empty(name) {
        return None;
    }
    Some(name.to_string())
}

#[cfg(test)]
mod tests {
    use super::brand_row_is_header_or_empty;

    #[test]
    fn name_header_is_skipped_case_insensitively() {
        assert!(brand_row_is_header_or_empty("name"));
        assert!(brand_row_is_header_or_empty("NAME"));
        assert!(brand_row_is_header_or_empty("Name"));
    }

    #[test]
    fn empty_cell_is_skipped() {
        assert!(brand_row_is_header_or_empty(""));
    }

    #[test]
    fn real_brand_is_not_skipped() {
        assert!(!brand_row_is_header_or_empty("Natura"));
        assert!(!brand_row_is_header_or_empty("name brand"));
    }
}
