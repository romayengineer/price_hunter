use ego_tree::NodeId;
use scraper::Html;
use scraper::node::Node;

use price_hunter_text::{self as domain_text, collapse_whitespace};

/// Finds the brand text rendered inside the product card. Recognized markup:
/// VTEX (`productBrandName` / `productBrandContainer`), Magento/Hyva
/// (`product-item-brand`), and `__brand`-suffixed headings (e.g. compreahora's
/// `list-item-ar-list-item__brand-HYP`). The VTEX product-name spans
/// (`productBrand` / `brandName`) are deliberately not brand elements.
pub(crate) fn brand_of(html: &Html, card_id: NodeId) -> Option<String> {
    let node = html.tree.get(card_id)?;
    for n in node.descendants() {
        let Node::Element(el) = n.value() else {
            continue;
        };
        if !is_brand_element(el) {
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
        if text.is_empty()
            || !text.chars().any(char::is_alphanumeric)
            || domain_text::contains_confident_price(&text)
            || text.chars().count() > 32
        {
            continue;
        }
        return Some(text);
    }
    None
}

/// Whether `el` looks like a brand element rather than the product name.
/// Recognized: VTEX (`productBrandName` / `productBrandContainer`),
/// Magento/Hyva (`product-item-brand`, or a `<strong class="product brand">`),
/// `__brand`-suffixed headings (e.g. compreahora's
/// `list-item-ar-list-item__brand-HYP`), FastStore `data-id="brand-name"`
/// (juleriaque), and any class containing `brand`/`marca` generically.
/// The VTEX product-name spans (`productBrand` / `brandName`) are
/// deliberately not brand elements.
fn is_brand_element(el: &scraper::node::Element) -> bool {
    if el.attr("data-id") == Some("brand-name") {
        return true;
    }
    if el.attr("data-testid").is_some_and(|v| v.to_ascii_lowercase().contains("brand")) {
        return true;
    }
    let classes: Vec<&str> = el.classes().collect();
    if classes.iter().any(|c| {
        let lc = c.to_ascii_lowercase();
        lc.contains("brand") || lc.contains("marca")
    }) {
        return true;
    }
    classes.iter().any(|c| {
        c.contains("productBrandName")
            || c.contains("productBrandContainer")
            || c.contains("product-item-brand")
            || c.contains("__brand")
    }) || (el.name() == "strong" && classes.contains(&"brand") && classes.contains(&"product"))
}
