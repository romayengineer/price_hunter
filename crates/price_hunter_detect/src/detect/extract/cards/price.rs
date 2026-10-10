use ego_tree::NodeId;
use scraper::Html;
use scraper::node::Node;

use price_hunter_model::Price;
use crate::detect::prices::classify_div;

/// Prefers the element-marked current price (`itemprop="price"`,
/// `data-price-type="finalPrice"`, FastStore `data-id="spot-price"`) inside
/// the price div, ignoring regular/old/base prices and installments.
pub(crate) fn current_price_of(html: &Html, id: NodeId) -> Option<Price> {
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
