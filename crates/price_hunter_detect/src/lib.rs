//! Product grid detection: HTML → [`price_hunter_model::Detection`].
//! Single responsibility: scraper-based grid traversal. Record types live
//! in `price_hunter_model`; matching/text helpers in
//! `price_hunter_matching` / `price_hunter_text`.

#![deny(missing_docs)]

pub mod detect;
