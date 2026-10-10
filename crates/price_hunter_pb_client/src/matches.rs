//! Parallel reads of stored `provider_product_matches` rows.
//!
//! One reason to change: how per-provider-product match reads are fanned out
//! (worker count, agent-per-worker policy).

use anyhow::{Context, Result};
use serde::Deserialize;

use price_hunter_model::{PriceStoreError, ProviderMatchRow};
use price_hunter_text::escape_filter;

/// Page shape of a `provider_product_matches` list response.
#[derive(Deserialize)]
struct MatchListResponse {
    /// Match rows.
    items: Vec<ProviderMatchRow>,
}

/// Maps an `anyhow` failure at the transport boundary into the domain port
/// error (the domain crate itself stays `anyhow`-free).
fn to_request(e: anyhow::Error) -> PriceStoreError {
    PriceStoreError::Request(format!("{e:#}"))
}

/// Parallel loader for stored match rows.
pub struct ParallelMatchLoader;

impl ParallelMatchLoader {
    /// Loads each provider product's pairs with an indexed filter query
    /// (`provider_product_id=<id>`) instead of paginating the whole table.
    /// Requests run in parallel workers, each with its own agent (ureq pools
    /// one connection per host by default, so a shared agent would serialize
    /// the workers).
    pub fn load(
        base: &str,
        token: &str,
        pp_ids: &[String],
    ) -> Result<Vec<ProviderMatchRow>, PriceStoreError> {
        const WORKERS: usize = 16;
        let mut items = Vec::new();
        let results = std::thread::scope(|scope| {
            let handles: Vec<_> = (0..WORKERS)
                .map(|w| {
                    scope.spawn(move || {
                        let agent = ureq::Agent::new();
                        let mut out = Vec::new();
                        for i in (w..pp_ids.len()).step_by(WORKERS) {
                            out.extend(fetch_pp_matches(&agent, base, token, &pp_ids[i])?);
                        }
                        Ok::<Vec<ProviderMatchRow>, anyhow::Error>(out)
                    })
                })
                .collect();
            handles
                .into_iter()
                .map(|handle| {
                    handle
                        .join()
                        .map_err(|_| to_request(anyhow::anyhow!("match loader panicked")))?
                        .map_err(to_request)
                })
                .collect::<Vec<Result<Vec<ProviderMatchRow>, PriceStoreError>>>()
        });
        for result in results {
            items.extend(result?);
        }
        Ok(items)
    }
}

/// Fetches all stored match rows for one provider product using the unique
/// index (a provider product maps to at most `products` rows, so a single
/// `per_page=500` request covers it).
pub fn fetch_pp_matches(
    agent: &ureq::Agent,
    base: &str,
    token: &str,
    provider_product_id: &str,
) -> Result<Vec<ProviderMatchRow>> {
    let filter = format!(
        "provider_product_id='{}'",
        escape_filter(provider_product_id)
    );
    let mut url = url::Url::parse(base).context("could not parse records url")?;
    url.query_pairs_mut()
        .append_pair("perPage", "500")
        .append_pair("filter", &filter);
    let res = agent
        .get(url.as_str())
        .set("Authorization", token)
        .call()
        .map_err(|e| anyhow::anyhow!("could not list matches: {e}"))?;
    let list: MatchListResponse = res
        .into_json()
        .map_err(|e| anyhow::anyhow!("could not parse matches: {e}"))?;
    Ok(list.items)
}
