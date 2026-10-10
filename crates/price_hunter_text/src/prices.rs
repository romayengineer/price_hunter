//! Price tokenizing, parsing, and price-div classification.

/// A price parsed out of raw text: numeric value plus the verbatim token.
#[derive(Debug, Clone, PartialEq)]
pub struct ParsedPrice {
    /// The parsed numeric value.
    pub value: f64,
    /// The raw price token as it appeared in the text.
    pub text: String,
}

/// Classifies a div's own text as prices, mirroring the detection pipeline:
/// confident tokens (with separators) win; otherwise a single bare 2–7 digit
/// token with no other content counts. Returns `None` when not price-like.
pub fn classify_text(text: &str) -> Option<Vec<ParsedPrice>> {
    let tokens = number_tokens(text);
    let confident: Vec<ParsedPrice> = tokens
        .iter()
        .filter(|t| has_separator(t))
        .filter_map(|t| {
            parse_price(t).map(|value| ParsedPrice {
                value,
                text: t.clone(),
            })
        })
        .collect();
    if !confident.is_empty() {
        return Some(confident);
    }
    let bare: Vec<&str> = tokens
        .iter()
        .filter(|t| !has_separator(t) && (2..=7).contains(&t.len()))
        .map(|s| s.as_str())
        .collect();
    if bare.len() == 1 && !text_has_content_other_than(text, bare[0]) {
        let t = bare[0];
        return Some(vec![ParsedPrice {
            value: t.parse().ok()?,
            text: t.to_string(),
        }]);
    }
    None
}

fn text_has_content_other_than(text: &str, token: &str) -> bool {
    text.replacen(token, "", 1)
        .chars()
        .any(|c| c.is_alphanumeric() || matches!(c, '-' | '%'))
}

/// Whether `text` contains any confident (separator-bearing) price token.
pub fn contains_confident_price(text: &str) -> bool {
    number_tokens(text).iter().any(|t| has_separator(t))
}

/// Classifies a div's own text as [`Price`](price_hunter_model::Price) values.
/// Thin [`classify_text`] adapter so the DOM traversal in
/// `price_hunter_detect` stays free of price-shape mapping.
pub fn classify_prices(text: &str) -> Option<Vec<price_hunter_model::Price>> {
    classify_text(text).map(|prices| {
        prices
            .into_iter()
            .map(|p| price_hunter_model::Price {
                value: p.value,
                text: p.text,
            })
            .collect()
    })
}

fn has_separator(token: &str) -> bool {
    token
        .chars()
        .any(|c| matches!(c, ' ' | '\u{a0}' | '.' | ',' | '\''))
}

/// Splits raw text into candidate number tokens, keeping `.`/`,`/`'` and
/// space-thousands (`1 234`) inside the token when followed by digits.
#[allow(clippy::cognitive_complexity)] // direct move; scanner shape pre-dates the split
pub fn number_tokens(text: &str) -> Vec<String> {
    let chars: Vec<char> = text.chars().collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        if !chars[i].is_ascii_digit() {
            i += 1;
            continue;
        }
        let mut j = i + 1;
        while j < chars.len() {
            let c = chars[j];
            if c.is_ascii_digit() {
                j += 1;
            } else if matches!(c, '.' | ',' | '\'')
                && j + 1 < chars.len()
                && chars[j + 1].is_ascii_digit()
            {
                j += 2;
            } else if matches!(c, ' ' | '\u{a0}') && is_thousands_group(&chars, j) {
                j += 1;
            } else {
                break;
            }
        }
        out.push(chars[i..j].iter().collect());
        i = j;
    }
    out
}

fn is_thousands_group(chars: &[char], j: usize) -> bool {
    let mut k = j + 1;
    while k < chars.len() && chars[k].is_ascii_digit() {
        k += 1;
    }
    k - (j + 1) == 3
}

/// Parses one number token, handling `242.100` (thousands), `12,99`
/// (decimal), `1.234,56`, and bare integers.
pub fn parse_price(token: &str) -> Option<f64> {
    let (int_part, frac) = split_decimal(token);
    let int_digits: String = int_part.chars().filter(|c| c.is_ascii_digit()).collect();
    if int_digits.is_empty() {
        return None;
    }
    let mut num = int_digits;
    if let Some(frac) = frac {
        num.push('.');
        num.push_str(&frac);
    }
    num.parse().ok()
}

#[allow(clippy::cognitive_complexity)] // direct move; separator cases pre-date the split
fn split_decimal(token: &str) -> (String, Option<String>) {
    let dot = token.rfind('.');
    let comma = token.rfind(',');
    let sep = match (dot, comma) {
        (Some(d), Some(c)) if d > c => Some(d),
        (Some(_), Some(c)) => Some(c),
        (Some(d), None) => {
            if digits_after(token, d) <= 2 {
                Some(d)
            } else {
                None
            }
        }
        (None, Some(c)) => {
            if digits_after(token, c) <= 2 {
                Some(c)
            } else {
                None
            }
        }
        (None, None) => None,
    };
    match sep {
        Some(i) => {
            let int_part = &token[..i];
            let frac: String = token[i + 1..]
                .chars()
                .filter(|c| c.is_ascii_digit())
                .collect();
            (int_part.to_string(), Some(frac))
        }
        None => (token.to_string(), None),
    }
}

fn digits_after(s: &str, from: usize) -> usize {
    s[from + 1..].chars().filter(|c| c.is_ascii_digit()).count()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_mixed_formats() {
        assert_eq!(parse_price("8.190"), Some(8190.0));
        assert_eq!(parse_price("12,99"), Some(12.99));
        assert_eq!(parse_price("1.234,56"), Some(1234.56));
        assert_eq!(parse_price("499"), Some(499.0));
    }

    #[test]
    fn classifies_confident_and_bare() {
        let prices = classify_text("$8.190").expect("price should be found");
        assert_eq!(prices.len(), 1);
        assert_eq!(prices[0].value, 8190.0);
        assert_eq!(number_tokens("$"), Vec::<String>::new());
        assert!(classify_text("No prices here.").is_none());
    }
}
