//! String similarity core: normalization, prepared comparison keys,
//! Sørensen-Dice scoring, and the length/prefix pre-filters.

use super::candidate::MIN_SCORE;
use super::size_parts::split_size;

/// Lowers the name, splits it into tokens on non-alphanumeric boundaries and
/// returns the sorted tokens joined by spaces. Sorting makes the comparison
/// order-insensitive, so "Light Blue Homme EDP 50" and "EDP 50 Light Blue
/// Homme" normalize to the same string.
pub(crate) fn normalize(name: &str) -> String {
    let mut tokens: Vec<String> = name
        .to_lowercase()
        .split(|c: char| !c.is_alphanumeric())
        .filter(|t| !t.is_empty())
        .map(str::to_owned)
        .collect();
    tokens.sort();
    tokens.join(" ")
}

/// Sørensen-Dice similarity between two product names (0.0–1.0).
pub fn similarity(a: &str, b: &str) -> f64 {
    strsim::sorensen_dice(&normalize(a), &normalize(b))
}

/// Comparison key for one name, precomputed once per `-match-products` run so
/// the `N * M` pair loop never re-normalizes. `stripped` mirrors exactly what
/// `strsim::sorensen_dice` sees (whitespace removed), and `bigrams` mirrors
/// its bigram multiset, so [`dice_normalized`] agrees with [`similarity`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PreparedName {
    /// `normalize(raw)` (sorted tokens, single-space joined).
    pub normalized: String,
    /// `normalized` with all whitespace removed (what Dice bigrams run over).
    pub stripped: String,
    /// Byte length of `stripped` (`strsim` measures `.len()` in bytes).
    pub byte_len: usize,
    /// Bigram multiset of `stripped` (chars zipped with a one-char offset).
    pub bigrams: Vec<(char, char)>,
}

/// Precomputes the comparison key for one raw name.
pub fn prepare_name(raw: &str) -> PreparedName {
    let normalized = normalize(raw);
    let stripped: String = normalized.chars().filter(|c| !c.is_whitespace()).collect();
    let byte_len = stripped.len();
    let bigrams: Vec<(char, char)> = stripped.chars().zip(stripped.chars().skip(1)).collect();
    PreparedName {
        normalized,
        stripped,
        byte_len,
        bigrams,
    }
}

/// The provider-side comparison key: `name` with its trailing size stripped
/// (falling back to the full name when nothing is left), matching the
/// previous per-pair `split_size` behavior in the backfill.
pub fn pp_match_key(name: &str) -> String {
    let (without_size, _) = split_size(name);
    if without_size.trim().is_empty() {
        name.to_string()
    } else {
        without_size
    }
}

/// Exact Sørensen-Dice over two precomputed keys. Agrees with
/// `strsim::sorensen_dice` on the normalized inputs (same whitespace
/// stripping, same `< 2` byte-length early-out, same multiset intersection).
pub fn dice_normalized(a: &PreparedName, b: &PreparedName) -> f64 {
    if a.stripped == b.stripped {
        return 1.0;
    }
    if a.byte_len < 2 || b.byte_len < 2 {
        return 0.0;
    }
    let mut counts: std::collections::HashMap<(char, char), usize> =
        std::collections::HashMap::new();
    for bigram in &a.bigrams {
        *counts.entry(*bigram).or_insert(0) += 1;
    }
    let mut intersection = 0usize;
    for bigram in &b.bigrams {
        if let Some(count) = counts.get_mut(bigram)
            && *count > 0
        {
            *count -= 1;
            intersection += 1;
        }
    }
    (2 * intersection) as f64 / (a.byte_len + b.byte_len - 2) as f64
}

/// Upper bound on the Dice score: the best two strings of these lengths can
/// do (every bigram of the shorter overlapping). A pair with
/// `max_dice < MIN_SCORE` can never reach the threshold — skipping it loses
/// no recall.
pub fn max_dice(a: &PreparedName, b: &PreparedName) -> f64 {
    if a.stripped == b.stripped {
        return 1.0;
    }
    if a.byte_len < 2 || b.byte_len < 2 {
        return 0.0;
    }
    (2 * a.bigrams.len().min(b.bigrams.len())) as f64 / (a.byte_len + b.byte_len - 2) as f64
}

/// Whether the pair can still reach `MIN_SCORE` on length grounds alone.
pub fn length_passes(a: &PreparedName, b: &PreparedName) -> bool {
    max_dice(a, b) >= MIN_SCORE
}

/// Probe prefix length for the bigram prefix filter: with
/// `tau = ceil(MIN_SCORE * n / 2)` the minimum multiset overlap any
/// `>= MIN_SCORE` pair needs, the first `n - tau + 1` bigrams (rare-first)
/// of the probe are guaranteed to hit the index. Using this lower-bound tau
/// only ever enlarges the probe, so candidate generation stays exact.
pub fn probe_prefix_len(bigram_count: usize) -> usize {
    if bigram_count == 0 {
        return 0;
    }
    let tau = ((MIN_SCORE * bigram_count as f64) / 2.0).ceil() as usize;
    let tau = tau.max(1).min(bigram_count);
    bigram_count - tau + 1
}
