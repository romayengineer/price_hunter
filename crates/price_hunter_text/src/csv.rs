//! RFC-4180 CSV text building (no `csv`/`anyhow`, no file I/O).
//! Single source of truth for escaping, table layout and the UTF-8 BOM so
//! Excel detects the encoding. Infrastructure writes the returned `String`
//! straight to disk.

/// Escapes one CSV field per RFC-4180: fields containing `,`, `"`, `\n` or
/// `\r` are wrapped in quotes with `"` doubled.
pub fn escape_field(field: &str) -> String {
    if field.contains([',', '"', '\n', '\r']) {
        format!("\"{}\"", field.replace('"', "\"\""))
    } else {
        field.to_string()
    }
}

/// Serializes one header + rows table to CSV text with a leading UTF-8 BOM.
pub fn tables_to_csv(header: &[String], rows: &[Vec<String>]) -> String {
    let mut out = String::from('\u{feff}');
    out.push_str(
        &header
            .iter()
            .map(|h| escape_field(h))
            .collect::<Vec<_>>()
            .join(","),
    );
    out.push('\n');
    for row in rows {
        out.push_str(
            &row.iter()
                .map(|c| escape_field(c))
                .collect::<Vec<_>>()
                .join(","),
        );
        out.push('\n');
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escape_field_quotes_commas_and_quotes() {
        assert_eq!(escape_field("plain"), "plain");
        assert_eq!(escape_field("a,b"), "\"a,b\"");
        assert_eq!(escape_field("say \"hi\""), "\"say \"\"hi\"\"\"");
    }
}
