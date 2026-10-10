use ego_tree::{NodeId, NodeRef};
use scraper::Html;
use scraper::node::Node;

use price_hunter_model::Price;

/// Groups price divs into per-product cards: one entry per distinct
/// [`card_of`] key, keeping the price-richest div when several divs map to
/// the same card. Returns `(card_key, price_div_id, prices)` triples.
pub(crate) fn group_cards(
    html: &Html,
    container_id: NodeId,
    price_divs: &[(NodeId, Vec<Price>)],
) -> Vec<(NodeId, NodeId, Vec<Price>)> {
    let mut cards: Vec<(NodeId, NodeId, Vec<Price>)> = Vec::new();
    for (id, prices) in price_divs {
        if !is_descendant_of(html, *id, container_id) {
            continue;
        }
        let key = card_of(html, *id, container_id);
        match cards.iter_mut().find(|(k, _, _)| *k == key) {
            Some((_, best_id, best_prices)) => {
                if prices.len() > best_prices.len() {
                    *best_id = *id;
                    *best_prices = prices.clone();
                }
            }
            None => cards.push((key, *id, prices.clone())),
        }
    }
    cards
}

/// Climbs from a price div to its per-product card: the child of the grid
/// container on the price div's ancestor chain. Descends one level through
/// list/table wrappers (`ul`/`ol`/`tbody`/`table` or `role="list"`) so cards
/// inside a `<ul><li>` grid still split correctly.
pub(crate) fn card_of(html: &Html, id: NodeId, container_id: NodeId) -> NodeId {
    let Some(mut node) = html.tree.get(id) else {
        return id;
    };
    let mut child = id;
    loop {
        let Some(parent) = node.parent() else {
            return child;
        };
        if parent.id() == container_id {
            if is_card_list_wrapper(&node) {
                return child;
            }
            return node.id();
        }
        child = node.id();
        node = parent;
    }
}

fn is_card_list_wrapper(node: &NodeRef<'_, Node>) -> bool {
    match node.value() {
        Node::Element(el) => {
            matches!(el.name(), "ul" | "ol" | "tbody" | "table") || el.attr("role") == Some("list")
        }
        _ => false,
    }
}

pub(crate) fn is_descendant_of(html: &Html, id: NodeId, container_id: NodeId) -> bool {
    let Some(node) = html.tree.get(id) else {
        return false;
    };
    node.ancestors().any(|a| a.id() == container_id)
}
