use std::collections::HashSet;

use ego_tree::{NodeId, NodeRef};
use scraper::Html;
use scraper::node::Node;

use super::super::prices::classify_div;
use price_hunter_domain::model::Price;
use price_hunter_domain::text::{self as domain_text, collapse_whitespace};

/// Groups price divs into per-product cards: one entry per distinct
/// [`card_of`] key, keeping the price-richest div when several divs map to
/// the same card. Returns `(card_key, price_div_id, prices)` triples.
pub(super) fn group_cards(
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

pub(super) fn current_price_of(html: &Html, id: NodeId) -> Option<Price> {
    let node = html.tree.get(id)?;
    for n in node.descendants() {
        let Node::Element(el) = n.value() else {
            continue;
        };
        let is_current_price = el.attr("itemprop") == Some("price")
            || el.attr("data-price-type") == Some("finalPrice")
            || el.attr("data-id") == Some("spot-price");
        if !is_current_price {
            continue;
        }
        let text: String = n
            .descendants()
            .filter_map(|x| match x.value() {
                Node::Text(t) => Some(&*t.text),
                _ => None,
            })
            .collect();
        if let Some(prices) = classify_div(&text) {
            return prices.last().cloned();
        }
    }
    None
}

pub(super) fn card_of(html: &Html, id: NodeId, container_id: NodeId) -> NodeId {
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

pub(super) fn is_descendant_of(html: &Html, id: NodeId, container_id: NodeId) -> bool {
    let Some(node) = html.tree.get(id) else {
        return false;
    };
    node.ancestors().any(|a| a.id() == container_id)
}

pub(super) fn product_link(html: &Html, card_id: NodeId) -> Option<String> {
    let node = html.tree.get(card_id)?;
    let mut fallback = None;
    let mut titled = None;
    for n in node.descendants() {
        let Node::Element(el) = n.value() else {
            continue;
        };
        if el.name() != "a" {
            continue;
        }
        let Some(href) = el.attr("href").map(str::trim) else {
            continue;
        };
        if href.is_empty() || domain_text::is_placeholder_href(href) {
            continue;
        }
        let is_structured = el.attr("data-role") == Some("product-item-name")
            || el.classes().any(|c| c.contains("product-item-name"));
        if is_structured {
            return Some(href.to_string());
        }
        if fallback.is_none() {
            fallback = Some(href.to_string());
        }
        if titled.is_none() && anchor_has_text(html, n.id()) {
            titled = Some(href.to_string());
        }
    }
    titled.or(fallback)
}

/// Whether the anchor carries any text of its own (a product-title link) as
/// opposed to being an icon-only link (image + no text).
fn anchor_has_text(html: &Html, id: NodeId) -> bool {
    let Some(node) = html.tree.get(id) else {
        return false;
    };
    let mut text = String::new();
    for child in node.descendants() {
        if let Node::Text(t) = child.value() {
            text.push_str(&t.text);
        }
    }
    !collapse_whitespace(&text).is_empty()
}

pub(super) fn card_images(html: &Html, card_id: NodeId) -> Vec<String> {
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

pub(super) fn detect_currency(html: &Html, card_id: NodeId) -> Option<String> {
    let node = html.tree.get(card_id)?;
    let text: String = node
        .descendants()
        .filter_map(|x| match x.value() {
            Node::Text(t) => Some(&*t.text),
            _ => None,
        })
        .collect();
    let text = text.to_uppercase();
    for (needle, code) in [
        ("US$", "USD"),
        ("U$S", "USD"),
        ("USD", "USD"),
        ("AR$", "ARS"),
        ("ARS", "ARS"),
        ("\u{20ac}", "EUR"),
        ("EUR", "EUR"),
        ("\u{a3}", "GBP"),
        ("GBP", "GBP"),
        ("R$", "BRL"),
        ("BRL", "BRL"),
    ] {
        if text.contains(needle) {
            return Some(code.to_string());
        }
    }
    None
}
