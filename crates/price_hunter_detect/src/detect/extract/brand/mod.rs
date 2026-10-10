mod heuristic;
mod resolve;
mod trusted;

pub(crate) use heuristic::brand_of;
pub(crate) use resolve::extract_brand_for_card;
pub(crate) use trusted::learn_trusted_signatures;
