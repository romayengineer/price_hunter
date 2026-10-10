//! Candidate blocking: brand partitioning plus the bigram prefix filter
//! and length check that prune the `N * M` pair space without losing recall.

use super::brand::brand_passes;
use super::similarity::{PreparedName, length_passes, probe_prefix_len};

/// One provider product with its precomputed comparison key and resolved
/// brand (`None` = unknown brand, compared against every brand group).
#[derive(Clone, Debug)]
pub struct PreparedProvider {
    /// Index into the caller's provider slice (stable for result mapping).
    pub index: usize,
    /// Precomputed key of [`pp_match_key`](super::similarity::pp_match_key).
    pub name: PreparedName,
    /// Resolved canonical brand key, or `None` when unknown.
    pub brand: Option<String>,
}

/// One canonical product with its precomputed comparison key and brand group
/// (`""` = unknown brand, compared against every provider).
#[derive(Clone, Debug)]
pub struct PreparedProduct {
    /// Index into the caller's product slice (stable for result mapping).
    pub index: usize,
    /// Precomputed key of the full display name.
    pub name: PreparedName,
    /// Canonical brand key, or `""` when the product has no brand.
    pub brand: String,
}

/// How many pairs each blocking stage removed.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BlockStats {
    /// `providers.len() * products.len()` before blocking.
    pub total_pairs: usize,
    /// Pairs excluded by brand partitioning (two known, different brands).
    pub brand_skipped: usize,
    /// Pairs with no probe-prefix bigram in the index (cannot reach
    /// `MIN_SCORE` by the prefix-filter guarantee).
    pub prefix_skipped: usize,
    /// Pairs that reached the length check but failed it.
    pub length_skipped: usize,
    /// Pairs that reached the exact Dice computation.
    pub scored: usize,
}

/// Generates the exact candidate pairs to score: brand partition + bigram
/// prefix filter, then a length check. Every pair scoring `>= MIN_SCORE`
/// under [`similarity`](super::similarity::similarity) is contained in the output — the filters only remove
/// pairs that provably cannot reach the threshold, plus cross-brand pairs
/// (the domain rule: different known brands never link).
///
/// Returns `(candidates, stats)` where each candidate is a
/// `(provider_index, product_index)` pair using the [`PreparedProvider::index`]
/// / [`PreparedProduct::index`] values (not slice positions).
pub fn plan_candidates(
    providers: &[PreparedProvider],
    products: &[PreparedProduct],
) -> (Vec<(usize, usize)>, BlockStats) {
    let mut stats = BlockStats {
        total_pairs: providers.len() * products.len(),
        ..BlockStats::default()
    };
    if providers.is_empty() || products.is_empty() {
        return (Vec::new(), stats);
    }
    let index = BigramIndex::build(products);
    let mut candidates = Vec::new();
    for pp in providers {
        plan_one_provider(pp, products, &index, &mut candidates, &mut stats);
    }
    (candidates, stats)
}

/// Bigram document frequencies plus the full bigram -> product postings over
/// the canonical products. The postings are a superset of any prefix index,
/// so probing them with the provider's rare-first prefix stays exact.
struct BigramIndex {
    doc_freq: std::collections::HashMap<(char, char), usize>,
    postings: std::collections::HashMap<(char, char), Vec<usize>>,
}

impl BigramIndex {
    fn build(products: &[PreparedProduct]) -> Self {
        let mut doc_freq = std::collections::HashMap::new();
        let mut postings: std::collections::HashMap<(char, char), Vec<usize>> =
            std::collections::HashMap::new();
        for (pos, product) in products.iter().enumerate() {
            let mut seen = std::collections::HashSet::new();
            for bigram in &product.name.bigrams {
                if seen.insert(*bigram) {
                    *doc_freq.entry(*bigram).or_insert(0) += 1;
                    postings.entry(*bigram).or_default().push(pos);
                }
            }
        }
        Self { doc_freq, postings }
    }

    /// Rare-first rank for probe ordering (unseen bigrams sort last; they
    /// match nothing and are dropped from the probe).
    fn rank(&self, bigram: &(char, char)) -> (usize, (char, char)) {
        (
            self.doc_freq.get(bigram).copied().unwrap_or(usize::MAX),
            *bigram,
        )
    }
}

/// Plans the candidates for one provider product: brand universe, then the
/// prefix probe (or exact matching for tiny names), then the length check.
fn plan_one_provider(
    pp: &PreparedProvider,
    products: &[PreparedProduct],
    index: &BigramIndex,
    candidates: &mut Vec<(usize, usize)>,
    stats: &mut BlockStats,
) {
    // Universe under brand partitioning: same-brand + unknown-brand
    // products, or everything when the provider brand is unknown.
    let universe: Vec<usize> = products
        .iter()
        .enumerate()
        .filter(|(_, p)| brand_passes(pp.brand.as_deref(), &p.brand))
        .map(|(pos, _)| pos)
        .collect();
    stats.brand_skipped += products.len() - universe.len();
    if universe.is_empty() {
        return;
    }
    if pp.name.bigrams.is_empty() {
        plan_tiny_provider(pp, products, &universe, candidates, stats);
        return;
    }
    let hits = probe_hits(pp, &universe, index);
    stats.prefix_skipped += universe.len() - hits.len();
    for pos in hits {
        let product = &products[pos];
        if !length_passes(&pp.name, &product.name) {
            stats.length_skipped += 1;
            continue;
        }
        candidates.push((pp.index, product.index));
        stats.scored += 1;
    }
}

/// Tiny names (no bigrams) only match exact-equal strings (Dice 1.0).
fn plan_tiny_provider(
    pp: &PreparedProvider,
    products: &[PreparedProduct],
    universe: &[usize],
    candidates: &mut Vec<(usize, usize)>,
    stats: &mut BlockStats,
) {
    for pos in universe {
        let product = &products[*pos];
        if pp.name.stripped == product.name.stripped {
            candidates.push((pp.index, product.index));
            stats.scored += 1;
        } else {
            stats.length_skipped += 1;
        }
    }
}

/// Union of posting lists for the provider's rare-first probe prefix,
/// restricted to the brand universe.
fn probe_hits(
    pp: &PreparedProvider,
    universe: &[usize],
    index: &BigramIndex,
) -> std::collections::HashSet<usize> {
    // Rare-first multiset order; the probe is the first `probe_prefix_len`
    // entries (duplicates kept for the prefix-size guarantee), looked up as
    // distinct bigrams present in the index.
    let mut ordered = pp.name.bigrams.clone();
    ordered.sort_by_key(|bigram| index.rank(bigram));
    let prefix_len = probe_prefix_len(ordered.len()).min(ordered.len());
    let in_universe: std::collections::HashSet<usize> = universe.iter().copied().collect();
    let mut hits = std::collections::HashSet::new();
    let mut seen_probe = std::collections::HashSet::new();
    for bigram in ordered.into_iter().take(prefix_len) {
        if !index.doc_freq.contains_key(&bigram) || !seen_probe.insert(bigram) {
            continue;
        }
        collect_postings(index, &bigram, &in_universe, &mut hits);
    }
    hits
}

/// Inserts the in-universe products posted under `bigram` into `hits`.
fn collect_postings(
    index: &BigramIndex,
    bigram: &(char, char),
    in_universe: &std::collections::HashSet<usize>,
    hits: &mut std::collections::HashSet<usize>,
) {
    if let Some(posted) = index.postings.get(bigram) {
        for pos in posted {
            if in_universe.contains(pos) {
                hits.insert(*pos);
            }
        }
    }
}
