//! Size handling: trailing-size splitting (`split_size`) and brand
//! stripping (`strip_brand`) for product names.

fn collapse_whitespace(text: &str) -> String {
    price_hunter_text::collapse_whitespace(text)
}

/// Recognized product-size units, case-insensitive.
fn is_size_unit(unit: &str) -> bool {
    matches!(
        unit.to_ascii_lowercase().as_str(),
        "ml" | "g" | "gr" | "l" | "lt"
    )
}

/// Normalizes a detected size: ml variants become `N ml`, other units keep
/// their own unit (`132 g` → `132 g`).
fn normalize_size(number: &str, unit: &str) -> String {
    let unit = unit.to_ascii_lowercase();
    if unit == "ml" {
        format!("{number} ml")
    } else {
        format!("{number} {unit}")
    }
}

fn consume_digits(chars: &[char], start: usize) -> usize {
    let mut i = start;
    while i < chars.len() && chars[i].is_ascii_digit() {
        i += 1;
    }
    i
}

fn skip_one_space(chars: &[char], idx: usize) -> usize {
    if idx < chars.len() && chars[idx].is_whitespace() {
        idx + 1
    } else {
        idx
    }
}

fn consume_alpha(chars: &[char], start: usize) -> usize {
    let mut j = start;
    while j < chars.len() && chars[j].is_ascii_alphabetic() {
        j += 1;
    }
    j
}

fn is_trailing_whitespace(chars: &[char], from: usize) -> bool {
    from == chars.len() || chars[from..].iter().all(|c| c.is_whitespace())
}

/// Scans a number (and optional unit) starting at index `i`, returning the
/// number's start, the normalized size, and the index just past it when it is
/// a recognizable size.
fn size_at(chars: &[char], i: usize) -> Option<(usize, String, usize)> {
    let num_start = i;
    let num_end = consume_digits(chars, i);
    let number: String = chars[num_start..num_end].iter().collect();
    let unit_start = skip_one_space(chars, num_end);
    let unit_end = consume_alpha(chars, unit_start);
    if unit_start < unit_end {
        let unit: String = chars[unit_start..unit_end].iter().collect();
        if is_size_unit(&unit) {
            return Some((num_start, normalize_size(&number, &unit), unit_end));
        }
        return None;
    }
    if is_trailing_whitespace(chars, unit_end) {
        return Some((num_start, format!("{number} ml"), unit_end));
    }
    None
}

/// Strips a trailing size out of `name` and returns it normalized. Recognized:
/// `100 ml`, `100ml`, `100 Ml`, `X50ML`, `132 g`, and a bare trailing number
/// (`edp 50` → `50 ml`). Returns `(name_without_size, Some(size))`, or
/// `(name, None)` when no size is present.
pub fn split_size(name: &str) -> (String, Option<String>) {
    let chars: Vec<char> = name.chars().collect();
    let mut last: Option<(usize, String)> = None;
    let mut i = 0;
    while i < chars.len() {
        if chars[i].is_ascii_digit()
            && let Some((start, size, next)) = size_at(&chars, i)
        {
            last = Some((start, size));
            i = next;
            continue;
        }
        i += 1;
    }
    match last {
        Some((start, size)) => {
            let before: String = chars[..start].iter().collect();
            (collapse_whitespace(&before), Some(size))
        }
        None => (name.to_string(), None),
    }
}

/// Removes `brand` from `name` (case-insensitive), collapsing the leftover
/// whitespace. An empty brand returns the name untouched.
pub fn strip_brand(name: &str, brand: &str) -> String {
    if brand.is_empty() {
        return collapse_whitespace(name);
    }
    let brand_lower: Vec<char> = brand.chars().map(|c| c.to_ascii_lowercase()).collect();
    let name_chars: Vec<char> = name.chars().collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i < name_chars.len() {
        if i + brand_lower.len() <= name_chars.len()
            && name_chars[i..i + brand_lower.len()]
                .iter()
                .map(|c| c.to_ascii_lowercase())
                .eq(brand_lower.iter().copied())
        {
            i += brand_lower.len();
            out.push(' ');
        } else {
            out.push(name_chars[i]);
            i += 1;
        }
    }
    collapse_whitespace(&out.into_iter().collect::<String>())
}
