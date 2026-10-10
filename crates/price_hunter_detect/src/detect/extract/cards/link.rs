use ego_tree::NodeId;
use scraper::Html;
use scraper::node::Node;

use price_hunter_text::{self as domain_text, collapse_whitespace};

/// Finds the product link inside a card: the structured
/// `product-item-name` anchor first, otherwise the first titled/textual
/// anchor, skipping placeholder/icon-only links.
pub(crate) fn product_link(html: &Html, card_id: NodeId) -> Option<String> {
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
