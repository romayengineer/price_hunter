use ego_tree::NodeId;
use scraper::Html;

use price_hunter_domain::matching::enrich_brand_with_opt;
use price_hunter_domain::model::{Price, Product};

mod brand;
mod cards;
mod name;
mod size;

// Helpers other `detect` modules reached via `extract::...` before the split
// keep their paths through these re-exports.
pub(super) use name::{find_structured_name, largest_text_block};
pub(super) use size::enrich_name_with_size;

use brand::{brand_of, extract_brand_for_card, learn_trusted_signatures};
use cards::{card_images, card_of, current_price_of, detect_currency, group_cards, product_link};
use name::guess_name;

pub(super) fn extract_products(
    html: &Html,
    container_id: NodeId,
    price_divs: &[(NodeId, Vec<Price>)],
) -> Vec<Product> {
    extract_products_inner(html, container_id, price_divs, None)
}

pub(super) fn extract_products_with_brands(
    html: &Html,
    container_id: NodeId,
    price_divs: &[(NodeId, Vec<Price>)],
    brands: &[String],
) -> Vec<Product> {
    extract_products_inner(html, container_id, price_divs, Some(brands))
}

fn extract_products_inner(
    html: &Html,
    container_id: NodeId,
    price_divs: &[(NodeId, Vec<Price>)],
    brands: Option<&[String]>,
) -> Vec<Product> {
    let cards = group_cards(html, container_id, price_divs);
    let trusted = brands
        .filter(|b| !b.is_empty())
        .map(|brands| learn_trusted_signatures(html, &cards, container_id, brands))
        .unwrap_or_default();
    let brand_candidates: Option<Vec<(String, String)>> = brands.map(|b| {
        b.iter()
            .enumerate()
            .map(|(i, name)| (format!("b{i}"), name.clone()))
            .collect()
    });
    cards
        .into_iter()
        .filter_map(|(_, price_div_id, prices)| {
            let price = current_price_of(html, price_div_id).or_else(|| prices.last().cloned())?;
            let card_id = card_of(html, price_div_id, container_id);
            let url = product_link(html, card_id);
            let base_name = guess_name(html, price_div_id, container_id);
            let sized_name =
                enrich_name_with_size(html, card_id, base_name, url.as_deref().unwrap_or(""));
            let (brand, final_name) = if let Some(cands) = brand_candidates.as_deref() {
                let brand_opt = extract_brand_for_card(html, card_id, &sized_name, cands, &trusted);
                enrich_brand_with_opt(sized_name, brand_opt)
            } else {
                let b = brand_of(html, card_id);
                enrich_brand_with_opt(sized_name, b)
            };
            Some(Product {
                name: final_name,
                price_text: price.text.clone(),
                price: price.value,
                url,
                images: card_images(html, card_id),
                currency: detect_currency(html, card_id),
                brand,
            })
        })
        .collect()
}
