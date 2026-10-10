//! Pure fuzzy-matching between provider products and canonical products
//! (and, for brand assignment, between provider product names and the brand
//! table). No PocketBase types here — the store feeds in plain rows and
//! persists the results.

/// Candidate blocking (brand partition + bigram prefix filter).
pub mod blocking;
/// Brand grouping, coverage scoring, and catalog lookup.
pub mod brand;
/// Scored-pair records, thresholds, and greedy group assignment.
pub mod candidate;
/// String similarity core (normalization, prepared keys, Dice).
pub mod similarity;
/// Trailing-size splitting and brand stripping for names.
pub mod size_parts;
/// Pure persistence decisions for scraped products (no I/O).
pub mod persist;
/// CSV cell parsers for brand/product imports (no file I/O).
pub mod csv;

pub use blocking::{BlockStats, PreparedProduct, PreparedProvider, plan_candidates};
pub use brand::{
    best_match, brand_coverage, brand_from_name, brand_key, brand_passes, enrich_brand_with_opt,
    is_valid_brand_text,
};
pub use candidate::{
    BRAND_MIN_SCORE, MIN_SCORE, MatchCandidate, assign_group, full_name, match_candidate,
};
pub use similarity::{
    PreparedName, dice_normalized, length_passes, max_dice, pp_match_key, prepare_name,
    probe_prefix_len, similarity,
};
pub(crate) use similarity::normalize;
pub use size_parts::{split_size, strip_brand};
pub use persist::{
    fold_latest_prices, missing_images, price_unchanged, product_size, resolve_currency,
    stale_images,
};
pub use csv::{brand_row_is_header_or_empty, parse_brand_row, parse_product_key, parse_product_row};

#[cfg(test)]
#[allow(clippy::cognitive_complexity)]
mod tests {
    use crate::*;

    #[test]
    fn normalize_is_case_and_order_insensitive() {
        assert_eq!(
            normalize("Light Blue Homme EDP 50"),
            normalize("edp 50 light blue homme")
        );
        assert_eq!(
            normalize("Adn Neroli Ectasy!!"),
            normalize("adn neroli ectasy")
        );
    }

    #[test]
    fn similarity_handles_word_reordering() {
        let score = similarity("Light Blue Homme EDP 50", "EDP 50 Light Blue Homme");
        assert!(
            score >= 0.9,
            "reordered words should score high, got {score}"
        );
    }

    #[test]
    fn similarity_lowers_for_different_names() {
        let score = similarity("adn neroli ecstasy", "rose spicy edp");
        assert!(
            score < MIN_SCORE,
            "unrelated names should score low, got {score}"
        );
    }

    #[test]
    fn full_name_joins_brand_and_name() {
        assert_eq!(
            full_name("yves saint laurent", "y l'elixir edp"),
            "yves saint laurent y l'elixir edp"
        );
    }

    #[test]
    fn full_name_skips_missing_parts() {
        assert_eq!(
            full_name("diesel", "fuel for life edt"),
            "diesel fuel for life edt"
        );
        assert_eq!(full_name("", "adn neroli ecstasy"), "adn neroli ecstasy");
    }

    #[test]
    fn full_name_trims_whitespace_parts() {
        assert_eq!(full_name("  ", "  a  "), "a");
    }

    #[test]
    fn split_size_extracts_trailing_ml_size() {
        assert_eq!(
            split_size("Gold Fresh Couture EDP 100 Ml"),
            ("Gold Fresh Couture EDP".to_string(), Some("100 ml".into()))
        );
        assert_eq!(
            split_size("edp 50"),
            ("edp".to_string(), Some("50 ml".into()))
        );
        assert_eq!(
            split_size("PAULVIC WOMAN X50ML"),
            ("PAULVIC WOMAN X".to_string(), Some("50 ml".into()))
        );
        assert_eq!(split_size("132 g"), ("".to_string(), Some("132 g".into())));
        assert_eq!(
            split_size("One Million EDT"),
            ("One Million EDT".to_string(), None)
        );
        // A bare number in the middle is not a size.
        assert_eq!(
            split_size("set 212 men edt 100 + deo"),
            ("set 212 men edt 100 + deo".to_string(), None)
        );
    }

    #[test]
    fn strip_brand_removes_case_insensitively() {
        assert_eq!(
            strip_brand("Adidas Vibes Smooth Pace", "adidas"),
            "Vibes Smooth Pace"
        );
        assert_eq!(
            strip_brand("Dolce & Gabbana Original EDT", "dolce & gabbana"),
            "Original EDT"
        );
        assert_eq!(
            strip_brand("Carolina Herrera 212 Vip", "carolina herrera"),
            "212 Vip"
        );
        assert_eq!(strip_brand("Plain Name", "diesel"), "Plain Name");
        assert_eq!(strip_brand("  spaced   out  ", ""), "spaced out");
    }

    #[test]
    fn full_name_improves_score_vs_name_only() {
        let brand_name_score = similarity(
            "EDT Diesel Fuel For Life",
            &full_name("diesel", "fuel for life edt"),
        );
        let name_only_score = similarity("EDT Diesel Fuel For Life", "fuel for life edt");
        assert!(
            brand_name_score > name_only_score,
            "including brand should score higher, got {brand_name_score} vs {name_only_score}"
        );
    }

    #[test]
    fn assign_group_picks_highest_and_does_not_reuse_products() {
        let candidates = vec![
            MatchCandidate {
                provider_product_id: "pp1".into(),
                product_id: "p1".into(),
                score: 0.8,
            },
            MatchCandidate {
                provider_product_id: "pp1".into(),
                product_id: "p2".into(),
                score: 0.9,
            },
            MatchCandidate {
                provider_product_id: "pp2".into(),
                product_id: "p1".into(),
                score: 0.95,
            },
        ];
        let winners = assign_group(&candidates);
        assert_eq!(
            winners,
            vec![
                MatchCandidate {
                    provider_product_id: "pp2".into(),
                    product_id: "p1".into(),
                    score: 0.95
                },
                MatchCandidate {
                    provider_product_id: "pp1".into(),
                    product_id: "p2".into(),
                    score: 0.9
                },
            ]
        );
    }

    #[test]
    fn brand_coverage_matches_embedded_brand() {
        assert_eq!(brand_coverage("Kevin Black EDT 100 Ml", "kevin"), 1.0);
        assert_eq!(
            brand_coverage("Puro Giesso Mujer EDT 100 Ml", "giesso"),
            1.0
        );
        assert_eq!(
            brand_coverage(
                "adolfo dominguez adn neroli ecstasy 100 ml",
                "adolfo dominguez"
            ),
            1.0
        );
        assert_eq!(brand_coverage("some unrelated name", "diesel"), 0.0);
        // one of two brand tokens present
        assert_eq!(brand_coverage("adolfo neroli", "adolfo dominguez"), 0.5);
        // name carries no brand token
        assert_eq!(brand_coverage("diesel", "adolfo dominguez"), 0.0);
    }

    #[test]
    fn dice_normalized_agrees_with_similarity() {
        let pairs = [
            ("Diesel Fuel For Life EDT 125 ml", "diesel fuel for life edt"),
            ("Light Blue Homme EDP 50", "EDP 50 Light Blue Homme"),
            ("adn neroli ecstasy", "rose spicy edp"),
            ("abcd", "abce"),
            ("a", "a"),
            ("a", "b"),
            ("", ""),
            ("", "nonempty"),
            ("ADN Neroli Ectasy!!", "adn neroli ecstasy 100 ml"),
            ("Kenzo Flower EDP 100 ml", "flower by kenzo edp 100ml"),
            ("Dior Sauvage EDT 100 ml", "sauvage parfum 60 ml"),
        ];
        for (a, b) in pairs {
            let expected = similarity(a, &pp_match_key(b));
            let got = dice_normalized(&prepare_name(a), &prepare_name(&pp_match_key(b)));
            assert!(
                (expected - got).abs() < 1e-9,
                "dice mismatch for {a:?} vs {b:?}: {expected} vs {got}"
            );
            // The length filter must never exclude a pair that reaches the
            // threshold (necessary condition, no recall lost).
            if expected >= MIN_SCORE {
                assert!(
                    length_passes(&prepare_name(a), &prepare_name(&pp_match_key(b))),
                    "length filter excluded {a:?} vs {b:?} scoring {expected}"
                );
            }
        }
    }

    #[test]
    fn pp_match_key_strips_size_with_fallback() {
        assert_eq!(
            pp_match_key("Diesel Fuel For Life EDT 125 ml"),
            "Diesel Fuel For Life EDT"
        );
        assert_eq!(pp_match_key("132 g"), "132 g");
        assert_eq!(pp_match_key("One Million EDT"), "One Million EDT");
    }

    #[test]
    fn brand_key_folds_case_and_accents() {
        assert_eq!(brand_key("Adidas"), brand_key("adidas"));
        assert_eq!(brand_key("  Carolina   Herrera "), "carolina herrera");
        assert_eq!(brand_key(""), "");
    }

    #[test]
    fn brand_passes_only_excludes_two_known_different_brands() {
        assert!(brand_passes(Some("diesel"), "diesel"));
        assert!(brand_passes(None, "diesel"));
        assert!(brand_passes(Some(""), "diesel"));
        assert!(brand_passes(Some("diesel"), ""));
        assert!(brand_passes(None, ""));
        assert!(!brand_passes(Some("diesel"), "adolfo dominguez"));
    }

    /// Every pair reaching `MIN_SCORE` under brute-force `similarity` must
    /// appear in the planned candidates (unknown brands: no brand pruning).
    #[test]
    fn plan_candidates_keeps_every_above_threshold_pair() {
        let providers = [
            "Diesel Fuel For Life EDT 125 ml",
            "Adolfo Dominguez ADN Neroli Ecstasy 100 ml",
            "Kenzo Flower EDP 100 ml",
            "abcd",
            "Completely Unrelated Name XYZ",
        ];
        let products = [
            "Diesel Fuel For Life EDT",
            "Adolfo Dominguez ADN Neroli Ectasy",
            "Flower by Kenzo EDP 100 ml",
            "abce",
            "Rose Spicy EDP",
        ];
        let prepared_providers: Vec<PreparedProvider> = providers
            .iter()
            .enumerate()
            .map(|(index, name)| PreparedProvider {
                index,
                name: prepare_name(&pp_match_key(name)),
                brand: None,
            })
            .collect();
        let prepared_products: Vec<PreparedProduct> = products
            .iter()
            .enumerate()
            .map(|(index, name)| PreparedProduct {
                index,
                name: prepare_name(name),
                brand: String::new(),
            })
            .collect();
        let (candidates, stats) = plan_candidates(&prepared_providers, &prepared_products);
        let planned: std::collections::HashSet<(usize, usize)> =
            candidates.into_iter().collect();
        assert_eq!(
            stats.total_pairs,
            providers.len() * products.len()
        );
        assert_eq!(
            stats.scored + stats.prefix_skipped + stats.length_skipped,
            stats.total_pairs - stats.brand_skipped
        );
        for (i, pp) in providers.iter().enumerate() {
            for (j, product) in products.iter().enumerate() {
                if similarity(&pp_match_key(pp), product) >= MIN_SCORE {
                    assert!(
                        planned.contains(&(i, j)),
                        "lost above-threshold pair {pp:?} vs {product:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn plan_candidates_partitions_known_brands() {
        let prepared_providers = vec![
            PreparedProvider {
                index: 0,
                name: prepare_name(&pp_match_key("Diesel Fuel For Life EDT 125 ml")),
                brand: Some("diesel".to_string()),
            },
            PreparedProvider {
                index: 1,
                name: prepare_name(&pp_match_key("Diesel Fuel For Life EDT 125 ml")),
                brand: None,
            },
        ];
        let prepared_products = vec![
            PreparedProduct {
                index: 0,
                name: prepare_name("Diesel Fuel For Life EDT"),
                brand: "diesel".to_string(),
            },
            PreparedProduct {
                index: 1,
                name: prepare_name("Diesel Fuel For Life EDT"),
                brand: "adolfo dominguez".to_string(),
            },
        ];
        let (candidates, stats) = plan_candidates(&prepared_providers, &prepared_products);
        let planned: std::collections::HashSet<(usize, usize)> =
            candidates.into_iter().collect();
        // Same-brand exact pair is kept; the cross-brand twin is pruned even
        // though its name is identical (domain rule: brands never cross).
        assert!(planned.contains(&(0, 0)));
        assert!(!planned.contains(&(0, 1)));
        assert!(stats.brand_skipped >= 1);
        // An unknown-brand provider with an exact name still reaches every
        // brand group (no brand pruning without a known provider brand).
        assert!(planned.contains(&(1, 0)));
        assert!(planned.contains(&(1, 1)));
    }

    #[test]
    fn best_match_picks_highest_score_and_longest_tie_break() {
        let candidates = vec![
            ("b1".to_string(), "adolfo".to_string()),
            ("b2".to_string(), "adolfo dominguez".to_string()),
            ("b3".to_string(), "diesel".to_string()),
        ];
        let (id, text, score) = best_match(
            "adolfo dominguez adn neroli ecstasy 100 ml",
            &candidates,
            brand_coverage,
            BRAND_MIN_SCORE,
        )
        .expect("brand should match");
        assert_eq!(id, "b2");
        assert_eq!(text, "adolfo dominguez");
        assert_eq!(score, 1.0);

        assert!(
            best_match(
                "completely unrelated",
                &candidates,
                brand_coverage,
                BRAND_MIN_SCORE
            )
            .is_none()
        );
    }
}
