use std::collections::HashSet;

use ego_tree::NodeId;
use scraper::Html;
use scraper::node::Node;

/// Collects the card's image URLs, deduplicated in document order.
pub(crate) fn card_images(html: &Html, card_id: NodeId) -> Vec<String> {
    let mut seen = HashSet::new();
    let mut out = Vec::new();
    let Some(node) = html.tree.get(card_id) else {
        return out;
    };
    for n in node.descendants() {
        let Node::Element(el) = n.value() else {
            continue;
        };
        if el.name() != "img" {
            continue;
        }
        let Some(src) = el.attr("src").map(str::trim) else {
            continue;
        };
        if src.is_empty() {
            continue;
        }
        if seen.insert(src.to_string()) {
            out.push(src.to_string());
        }
    }
    out
}
