use std::collections::{HashMap, HashSet};

use ego_tree::NodeId;
use scraper::Html;
use scraper::node::Node;

use price_hunter_matching::{
    BRAND_MIN_SCORE, best_match, brand_coverage, is_valid_brand_text,
};
use price_hunter_model::Price;
use price_hunter_text::collapse_whitespace;

/// Learns the DOM signatures that hold brands across the grid: a signature
/// (tag + classes + `data-id`) counts as trusted when its brand-like texts
/// match the catalog on ~25% of cards (or ≥50% precision with ≥20% recall).
pub(crate) fn learn_trusted_signatures(
    html: &Html,
    cards: &[(NodeId, NodeId, Vec<Price>)],
    container_id: NodeId,
    brands: &[String],
) -> HashSet<String> {
    let brand_candidates: Vec<(String, String)> = brands
        .iter()
        .enumerate()
        .map(|(i, b)| (format!("b{i}"), b.clone()))
        .collect();
    // we stored key = card_of result, need actual card ids to inspect;
    // recompute from price divs would be ideal, but we have card key already.
    // To avoid extra work, collect distinct keys.
    let card_ids: Vec<NodeId> = cards.iter().map(|(key, _, _)| *key).collect();
    // dedup
    let mut uniq: Vec<NodeId> = Vec::new();
    for id in card_ids {
        if !uniq.contains(&id) {
            uniq.push(id);
        }
    }
    // also include cards derived from container directly if key dedup already covered,
    // fallback to all card keys that are descendants
    if uniq.is_empty() {
        return HashSet::new();
    }
    let total = uniq.len() as f64;
    let mut sig_hits: HashMap<String, usize> = HashMap::new();
    let mut sig_total: HashMap<String, usize> = HashMap::new();
    for card_id in &uniq {
        let Some(node) = html.tree.get(*card_id) else {
            continue;
        };
        let mut seen_sigs: HashSet<String> = HashSet::new();
        for n in node.descendants() {
            let Node::Element(el) = n.value() else {
                continue;
            };
            let sig = signature_of(el);
            if !seen_sigs.insert(sig.clone()) {
                continue;
            }
            let text: String = n
                .descendants()
                .filter_map(|x| match x.value() {
                    Node::Text(t) => Some(&*t.text),
                    _ => None,
                })
                .collect();
            let text = collapse_whitespace(&text);
            if !is_valid_brand_text(&text) {
                continue;
            }
            *sig_total.entry(sig.clone()).or_insert(0) += 1;
            if best_match(&text, &brand_candidates, brand_coverage, BRAND_MIN_SCORE).is_some() {
                *sig_hits.entry(sig).or_insert(0) += 1;
            }
        }
    }
    let mut trusted = HashSet::new();
    for (sig, hits) in sig_hits {
        let h = hits as f64;
        let tot = *sig_total.get(&sig).unwrap_or(&0) as f64;
        if h / total >= 0.25 {
            trusted.insert(sig.clone());
        }
        if tot > 0.0 && h / tot >= 0.5 && h / total >= 0.20 {
            trusted.insert(sig);
        }
    }
    // remove the container id itself if accidentally learned - not needed.
    let _ = container_id;
    trusted
}

/// Returns the brand-like text on a trusted signature inside `card`, if any.
/// Validates length/price filters but accepts unknown brands (stored raw).
pub(crate) fn trusted_brand_of(
    html: &Html,
    card_id: NodeId,
    trusted: &HashSet<String>,
) -> Option<String> {
    if trusted.is_empty() {
        return None;
    }
    let node = html.tree.get(card_id)?;
    // prefer signatures with most hits first - sort trusted by insertion order is not stable,
    // so just iterate; first valid wins.
    for n in node.descendants() {
        let Node::Element(el) = n.value() else {
            continue;
        };
        let sig = signature_of(el);
        if !trusted.contains(&sig) {
            continue;
        }
        let text: String = n
            .descendants()
            .filter_map(|x| match x.value() {
                Node::Text(t) => Some(&*t.text),
                _ => None,
            })
            .collect();
        let text = collapse_whitespace(&text);
        if !is_valid_brand_text(&text) {
            continue;
        }
        return Some(text);
    }
    None
}

fn signature_of(el: &scraper::node::Element) -> String {
    let mut classes: Vec<&str> = el.classes().collect();
    classes.sort_unstable();
    let class_part = classes.join(",");
    let data_id = el.attr("data-id").unwrap_or("");
    if data_id.is_empty() {
        format!("{}:{}", el.name(), class_part)
    } else {
        format!("{}:{}:{}", el.name(), class_part, data_id)
    }
}
