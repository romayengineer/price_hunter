use ego_tree::NodeId;
use scraper::Html;
use scraper::node::Node;

use price_hunter_domain::text::{self as domain_text, collapse_whitespace, find_size_in_text};
use price_hunter_domain::text::size_from_url;

/// Lifts the product size out of a VTEX-style SKU selector inside the card.
/// Prefers the option marked `--selected`, falling back to the first one that
/// carries a size.
pub(in crate::detect) fn size_from_sku_selector(html: &Html, card_id: NodeId) -> Option<String> {
    let node = html.tree.get(card_id)?;
    let mut first: Option<String> = None;
    for n in node.descendants() {
        let Node::Element(el) = n.value() else {
            continue;
        };
        if !el.classes().any(|c| c.contains("skuSelectorItem")) {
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
        let Some(size) = find_size_in_text(&text) else {
            continue;
        };
        if el.classes().any(|c| c.contains("selected")) {
            return Some(size);
        }
        if first.is_none() {
            first = Some(size);
        }
    }
    first
}

/// Lifts the size out of a FastStore / generic card (juleriaque):
/// looks for `data-fs-product-card-sku-variant` or `data-id="presentation-variants"`
/// or any short text inside the card that matches a size pattern.
fn size_from_generic_card(html: &Html, card_id: NodeId) -> Option<String> {
    let node = html.tree.get(card_id)?;
    for n in node.descendants() {
        let Node::Element(el) = n.value() else {
            continue;
        };
        // FastStore variant: data-fs-product-card-sku-variant or presentation-variants container
        let is_variant = el.attr("data-fs-product-card-sku-variant").is_some()
            || el.attr("data-id") == Some("presentation-variants")
            || el.attr("data-fs-product-card-sku-variants").is_some();
        if !is_variant {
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
        if let Some(size) = find_size_in_text(&text) {
            return Some(size);
        }
    }
    // fallback: any descendant short text that looks like a size and is not a price
    for n in node.descendants() {
        let Node::Element(el) = n.value() else {
            continue;
        };
        // skip price-like elements
        if el.attr("data-id") == Some("spot-price") || el.attr("data-id") == Some("list-price") {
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
        if text.chars().count() > 16 {
            continue;
        }
        if domain_text::contains_confident_price(&text) {
            continue;
        }
        if let Some(size) = find_size_in_text(&text) {
            return Some(size);
        }
    }
    None
}

/// Ensures the extracted product name carries its size. Names that already
/// include a size are returned unchanged. Otherwise the size is taken from the
/// card's SKU selector (selected option first), then from a generic FastStore
/// variant, then from the product URL, and finally by appending `ml` to a
/// trailing bare number (e.g. `edp 50`).
pub(in crate::detect) fn enrich_name_with_size(
    html: &Html,
    card_id: NodeId,
    name: String,
    url: &str,
) -> String {
    if domain_text::has_size(&name) {
        return name;
    }
    if let Some(size) = size_from_sku_selector(html, card_id) {
        return format!("{name} {size}");
    }
    if let Some(size) = size_from_generic_card(html, card_id) {
        return format!("{name} {size}");
    }
    if let Some(size) = size_from_url(url) {
        return format!("{name} {size}");
    }
    if domain_text::has_trailing_bare_number(&name) {
        return format!("{name} ml");
    }
    name
}
