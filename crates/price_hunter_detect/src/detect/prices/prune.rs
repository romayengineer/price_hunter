use std::collections::HashMap;

use ego_tree::NodeId;
use scraper::Html;
use scraper::node::Node;

use super::is_div;
use crate::detect::extract::{find_structured_name, largest_text_block};
use price_hunter_model::Price;

/// Drops price divs that are ancestors of another price div (keeps the
/// innermost ones).
pub(crate) fn drop_ancestor_price_divs(
    html: &Html,
    price_divs: Vec<(NodeId, Vec<Price>)>,
) -> Vec<(NodeId, Vec<Price>)> {
    let ids: Vec<NodeId> = price_divs.iter().map(|(id, _)| *id).collect();
    price_divs
        .into_iter()
        .filter(|(id, _)| {
            !ids.iter()
                .any(|other| *other != *id && is_ancestor_of(html, *id, *other))
        })
        .collect()
}

fn is_ancestor_of(html: &Html, ancestor: NodeId, descendant: NodeId) -> bool {
    let Some(node) = html.tree.get(descendant) else {
        return false;
    };
    node.ancestors().any(|a| a.id() == ancestor)
}

/// Whether a price div already carries a product name (structured anchor or
/// a long text block), used to veto merging it into its parent.
pub(crate) fn price_div_is_named(html: &Html, id: NodeId) -> bool {
    let Some(node) = html.tree.get(id) else {
        return false;
    };
    if find_structured_name(&node).is_some() {
        return true;
    }
    largest_text_block(&node)
        .map(|b| b.chars().count() >= 6)
        .unwrap_or(false)
}

/// Maps each div to the text directly owned by it (nearest-div ancestor of
/// each text node).
pub(crate) fn own_texts(html: &Html) -> HashMap<NodeId, String> {
    let mut map: HashMap<NodeId, String> = HashMap::new();
    for node in html.tree.nodes() {
        let Node::Text(text) = node.value() else {
            continue;
        };
        for anc in node.ancestors() {
            if let Node::Element(el) = anc.value()
                && is_div(el)
            {
                map.entry(anc.id()).or_default().push_str(&text.text);
                break;
            }
        }
    }
    map
}
