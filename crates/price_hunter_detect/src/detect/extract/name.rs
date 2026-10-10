use ego_tree::{NodeId, NodeRef};
use scraper::Html;
use scraper::node::Node;

use price_hunter_domain::text::{self as domain_text, collapse_whitespace};

pub(super) fn guess_name(html: &Html, id: NodeId, container_id: NodeId) -> String {
    let Some(mut node) = html.tree.get(id) else {
        return String::new();
    };
    let mut best_block = String::new();
    loop {
        if let Some(name) = find_structured_name(&node) {
            return name;
        }
        if let Some(block) = largest_text_block(&node)
            && block.chars().count() > best_block.chars().count()
        {
            best_block = block;
        }
        let Some(parent) = node.parent() else {
            return best_block;
        };
        if parent.id() == container_id {
            return best_block;
        }
        node = parent;
    }
}

pub(in crate::detect) fn find_structured_name(node: &NodeRef<'_, Node>) -> Option<String> {
    if let Some(name) = faststore_product_name(node) {
        return Some(name);
    }
    if let Some(name) = product_item_name_anchor(node) {
        return Some(name);
    }
    generic_anchor_or_image_name(node)
}

/// FastStore / juleriaque: h2[data-id="product-name"] (+ optional
/// h4[data-id="product-description"]).
fn faststore_product_name(node: &NodeRef<'_, Node>) -> Option<String> {
    for n in node.descendants() {
        let Node::Element(el) = n.value() else {
            continue;
        };
        if el.attr("data-id") == Some("product-name") {
            let name: String = n
                .descendants()
                .filter_map(|x| match x.value() {
                    Node::Text(t) => Some(&*t.text),
                    _ => None,
                })
                .collect();
            let name = collapse_whitespace(&name);
            if name.is_empty() || domain_text::contains_confident_price(&name) {
                continue;
            }
            // append description if present nearby in the same card
            let mut desc_text = String::new();
            for m in node.descendants() {
                let Node::Element(e) = m.value() else {
                    continue;
                };
                if e.attr("data-id") == Some("product-description") {
                    let d: String = m
                        .descendants()
                        .filter_map(|x| match x.value() {
                            Node::Text(t) => Some(&*t.text),
                            _ => None,
                        })
                        .collect();
                    let d = collapse_whitespace(&d);
                    if !d.is_empty() && !domain_text::contains_confident_price(&d) {
                        desc_text = d;
                        break;
                    }
                }
            }
            if desc_text.is_empty() {
                return Some(name);
            }
            return Some(format!("{name} {desc_text}"));
        }
    }
    None
}

/// Magento/Hyva-style `a[data-role="product-item-name"]` (or the
/// `product-item-name` class): `title`/`aria-label` first, then link text.
fn product_item_name_anchor(node: &NodeRef<'_, Node>) -> Option<String> {
    for n in node.descendants() {
        let Node::Element(el) = n.value() else {
            continue;
        };
        if el.name() != "a" {
            continue;
        }
        let is_product_name = el.attr("data-role") == Some("product-item-name")
            || el.classes().any(|c| c.contains("product-item-name"));
        if !is_product_name {
            continue;
        }
        for attr in ["title", "aria-label"] {
            if let Some(t) = el.attr(attr) {
                let t = t.trim();
                if !t.is_empty() {
                    return Some(t.to_string());
                }
            }
        }
        let text: String = n
            .descendants()
            .filter_map(|x| match x.value() {
                Node::Text(t) => Some(&*t.text),
                _ => None,
            })
            .collect();
        let text = collapse_whitespace(&text);
        if !text.is_empty() && !domain_text::contains_confident_price(&text) {
            return Some(text);
        }
    }
    None
}

/// Generic fallback: any anchor's `title`/`aria-label` or text, else an
/// image's `alt`.
fn generic_anchor_or_image_name(node: &NodeRef<'_, Node>) -> Option<String> {
    for n in node.descendants() {
        match n.value() {
            Node::Element(el) if el.name() == "a" => {
                for attr in ["title", "aria-label"] {
                    if let Some(t) = el.attr(attr) {
                        let t = t.trim();
                        if !t.is_empty() {
                            return Some(t.to_string());
                        }
                    }
                }
                let text: String = n
                    .descendants()
                    .filter_map(|x| match x.value() {
                        Node::Text(t) => Some(&*t.text),
                        _ => None,
                    })
                    .collect();
                let text = collapse_whitespace(&text);
                if !text.is_empty() && !domain_text::contains_confident_price(&text) {
                    return Some(text);
                }
            }
            Node::Element(el) if el.name() == "img" => {
                if let Some(a) = el.attr("alt") {
                    let a = a.trim();
                    if !a.is_empty() {
                        return Some(a.to_string());
                    }
                }
            }
            _ => {}
        }
    }
    None
}

pub(in crate::detect) fn largest_text_block(node: &NodeRef<'_, Node>) -> Option<String> {
    let mut best_block = String::new();
    for n in node.descendants() {
        if let Node::Text(t) = n.value() {
            let s = collapse_whitespace(&t.text);
            if !s.is_empty()
                && !domain_text::contains_confident_price(&s)
                && s.chars().any(|c| c.is_alphabetic())
                && s.chars().count() > best_block.chars().count()
            {
                best_block = s;
            }
        }
    }
    if best_block.is_empty() {
        None
    } else {
        Some(best_block)
    }
}
