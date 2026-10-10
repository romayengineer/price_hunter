use ego_tree::NodeId;
use scraper::Html;
use scraper::node::Element;

use price_hunter_model::Price;

mod merge;
mod own_text;
mod prune;
mod span_path;

pub(crate) use merge::merge_price_groups;
pub(crate) use own_text::{classify_div, price_divs_from_own_text};
pub(crate) use prune::{drop_ancestor_price_divs, own_texts};
pub(crate) use span_path::{has_product_price_spans, price_divs_from_product_price_spans};

/// Finds the leaf price divs in the page: spans path when `product-price`
/// markup dominates, otherwise the generic own-text path, followed by the
/// sibling-merge and ancestor-prune passes.
pub(crate) fn find_price_divs(html: &Html) -> Vec<(NodeId, Vec<Price>)> {
    let own = own_texts(html);
    let leaf = if has_product_price_spans(html) {
        let candidates = price_divs_from_product_price_spans(html);
        if candidates.len() >= 2 {
            candidates
        } else {
            price_divs_from_own_text(html, &own)
        }
    } else {
        price_divs_from_own_text(html, &own)
    };
    let merged = merge_price_groups(html, &own, leaf);
    drop_ancestor_price_divs(html, merged)
}

/// Whether an element is a `div`.
pub(crate) fn is_div(el: &Element) -> bool {
    el.name() == "div"
}
