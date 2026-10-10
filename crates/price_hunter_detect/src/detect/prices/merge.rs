use std::collections::{HashMap, HashSet};

use ego_tree::NodeId;
use scraper::Html;
use scraper::node::Node;

use super::is_div;
use super::prune::price_div_is_named;
use price_hunter_model::Price;

/// Merges sibling leaf price divs into their empty-text parent div when the
/// parent holds at least two price children and none of them is named.
pub(crate) fn merge_price_groups(
    html: &Html,
    own: &HashMap<NodeId, String>,
    leaf: Vec<(NodeId, Vec<Price>)>,
) -> Vec<(NodeId, Vec<Price>)> {
    let leaf_ids: HashSet<NodeId> = leaf.iter().map(|(id, _)| *id).collect();
    let mut merged_into: HashMap<NodeId, NodeId> = HashMap::new();
    let nodes: Vec<_> = html.tree.nodes().collect();
    for node in nodes.iter() {
        let Node::Element(el) = node.value() else {
            continue;
        };
        if !is_div(el) {
            continue;
        }
        let id = node.id();
        let price_children: Vec<NodeId> = node
            .children()
            .filter(|c| leaf_ids.contains(&c.id()))
            .map(|c| c.id())
            .collect();
        if price_children.len() < 2 {
            continue;
        }
        if !own.get(&id).map(|t| t.trim().is_empty()).unwrap_or(true) {
            continue;
        }
        if price_children
            .iter()
            .any(|cid| price_div_is_named(html, *cid))
        {
            continue;
        }
        for cid in &price_children {
            merged_into.insert(*cid, id);
        }
    }
    let mut result: Vec<(NodeId, Vec<Price>)> = Vec::new();
    for (cid, prices) in leaf {
        let pid = merged_into.get(&cid).copied().unwrap_or(cid);
        if let Some(entry) = result.iter_mut().find(|(eid, _)| *eid == pid) {
            entry.1 = prices;
        } else {
            result.push((pid, prices));
        }
    }
    result
}
