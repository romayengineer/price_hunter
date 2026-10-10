//! Product grid detection: HTML → [`price_hunter_domain::model::Detection`].
//! Single responsibility: scraper-based grid traversal. Record types live
//! in `price_hunter_domain::model`; matching/text helpers in
//! `price_hunter_domain`.

#![deny(missing_docs)]

pub mod detect;
