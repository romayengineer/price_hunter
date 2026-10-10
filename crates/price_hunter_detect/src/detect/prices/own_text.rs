use std::collections::HashMap;

use ego_tree::NodeId;
use scraper::Html;
use scraper::node::Node;

use super::is_div;
use price_hunter_model::Price;
use price_hunter_text as domain_text;

/// Collects price divs via each div's own text (the generic path).
pub(crate) fn price_divs_from_own_text(
    html: &Html,
    own: &HashMap<NodeId, String>,
) -> Vec<(NodeId, Vec<Price>)> {
    let mut out = Vec::new();
    for node in html.tree.nodes() {
        let Node::Element(el) = node.value() else {
            continue;
        };
        if !is_div(el) {
            continue;
        }
        let Some(text) = own.get(&node.id()) else {
            continue;
        };
        if let Some(prices) = classify_div(text) {
            out.push((node.id(), prices));
        }
    }
    out
}

/// Classifies a div's own text as prices, if any.
pub(crate) fn classify_div(text: &str) -> Option<Vec<Price>> {
    domain_text::classify_prices(text)
}
