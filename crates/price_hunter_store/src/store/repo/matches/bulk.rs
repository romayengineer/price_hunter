use anyhow::Result;

use price_hunter_model::{PriceStoreError, ProviderMatchRow};

use super::super::to_request;
use super::query::fetch_pp_matches;

/// Parallel loader for stored match rows.
///
/// One reason to change: how per-provider-product match reads are fanned out
/// (worker count, agent-per-worker policy).
pub(crate) struct ParallelMatchLoader;

impl ParallelMatchLoader {
    /// Loads each provider product's pairs with an indexed filter query
    /// (`provider_product_id=<id>`, ~1-2 ms) instead of paginating the whole
    /// table — a full OFFSET scan takes ~140 ms/page and scales with the cache
    /// size. Requests run in parallel workers, each with its own agent (ureq
    /// pools one connection per host by default, so a shared agent would
    /// serialize the workers).
    pub(crate) fn load(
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
