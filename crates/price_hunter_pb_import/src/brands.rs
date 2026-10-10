use anyhow::{Context, Result};

use price_hunter_matching::csv::parse_brand_row;
use price_hunter_model::BrandRow;
use price_hunter_text::escape_filter;

use crate::PbImporter;
use crate::error::Error;
use price_hunter_pb_repo::tables::{BRANDS_COLLECTION, BrandPayload};
use crate::RowOutcome;

impl PbImporter {
    /// Imports the canonical brand list from a CSV with a single column
    /// (brand name). A leading `name` header row, empty rows and duplicates
    /// are skipped. Returns `(created, skipped)` counts for the caller to
    /// present.
    pub fn import_brands_csv(&self, path: &std::path::Path) -> Result<(usize, usize), Error> {
        self.import_brands_csv_inner(path).map_err(Error::from)
    }

    /// The `anyhow`-typed body behind [`PbImporter::import_brands_csv`].
    fn import_brands_csv_inner(&self, path: &std::path::Path) -> Result<(usize, usize)> {
        let mut reader = csv::Reader::from_path(path)
            .with_context(|| format!("could not read CSV at {}", path.display()))?;
        let mut created = 0usize;
        let mut skipped = 0usize;
        for result in reader.records() {
            let record =
                result.with_context(|| format!("could not parse CSV at {}", path.display()))?;
            match self.import_brand_row(&record)? {
                RowOutcome::Created => created += 1,
                RowOutcome::Skipped => skipped += 1,
            }
        }
        Ok((created, skipped))
    }

    /// Imports one brand row, skipping empty values, the `name` header, and
    /// names already present.
    fn import_brand_row(&self, record: &csv::StringRecord) -> Result<RowOutcome> {
        let Some(name) = parse_brand_row(record.get(0).unwrap_or_default()) else {
            return Ok(RowOutcome::Skipped);
        };
        if self.find_brand(&name)?.is_some() {
            return Ok(RowOutcome::Skipped);
        }
        self.pb
            .post_json::<serde_json::Value>(
                &self.pb.collection_url(BRANDS_COLLECTION),
                &serde_json::to_string(&BrandPayload { name: name.clone() })?,
            )
            .map_err(|e| anyhow::anyhow!("could not import brand {name:?}: {e}"))
            .map(|_| RowOutcome::Created)
    }

    /// Returns the existing brand row for `name`.
    fn find_brand(&self, name: &str) -> Result<Option<BrandRow>> {
        let filter = format!("name='{}'", escape_filter(name));
        let url = self
            .pb
            .records_url(BRANDS_COLLECTION, Some(&filter), 1)
            .context("could not look up brand")?;
        let page = self
            .pb
            .get_json::<price_hunter_pb_client::Page<BrandRow>>(&url)
            .context("could not look up brand")?;
        Ok(page.items.into_iter().next())
    }
}
