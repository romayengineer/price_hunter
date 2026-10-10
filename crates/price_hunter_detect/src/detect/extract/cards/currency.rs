use ego_tree::NodeId;
use scraper::Html;
use scraper::node::Node;

/// Best-effort currency detection from the card's text (a bare `$` alone
/// does not force a currency).
pub(crate) fn detect_currency(html: &Html, card_id: NodeId) -> Option<String> {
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
