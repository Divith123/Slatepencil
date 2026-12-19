//! What a person typed into a "names" box, and how names are compared and shown.
//!
//! - [`parse_names`]: a list of names, cleaned, de-duplicated without regard to case, and split into
//!   those that fit and those that are too long.
//! - [`compare_names`]: orders "Class 2" before "Class 10" and "A" before "B", ignoring case and
//!   accents, exactly as the legacy `localeCompare("en", { numeric: true, sensitivity: "base" })`.
//! - [`person_key`] and [`full_name`].
//!
//! ```
//! use domain_core::names::{compare_names, parse_names, split_names};
//! use std::cmp::Ordering;
//!
//! let parsed = parse_names(&split_names("Class 5, class 5;\n Class 6 ,"), 40);
//! assert_eq!(parsed.names, ["Class 5", "Class 6"]);
//! assert_eq!(compare_names("Class 2", "Class 10"), Ordering::Less);
//! assert_eq!(compare_names("a", "A"), Ordering::Equal);
//! ```

mod collation_data;

use std::{cmp::Ordering, collections::HashSet};

use collation_data::{DIGIT_RANK, EXPANSIONS, FOLDS, LAST_RANK, RANKS};

use crate::text::{collapse_spaces, is_js_space};

/// The names that fit, and the ones that were longer than allowed.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ParsedNames {
    /// Each name once, in the order first typed, with the case first typed.
    pub names: Vec<String>,
    /// Names longer than the limit (counted in UTF-16 units, as JavaScript counts).
    pub too_long: Vec<String>,
}

/// Splits one string typed into a names box on commas, semicolons and new lines.
#[must_use]
pub fn split_names(text: &str) -> Vec<&str> {
    text.split(['\n', ',', ';']).collect()
}

/// Cleans a list of names: whitespace collapsed, empty ones dropped, duplicates (ignoring case)
/// dropped, and any longer than `max_len` set aside.
#[must_use]
pub fn parse_names(items: &[&str], max_len: usize) -> ParsedNames {
    let mut seen = HashSet::new();
    let mut parsed = ParsedNames::default();
    for item in items {
        let name = collapse_spaces(item);
        if name.is_empty() {
            continue;
        }
        if name.encode_utf16().count() > max_len {
            parsed.too_long.push(name);
            continue;
        }
        if seen.insert(name.to_lowercase()) {
            parsed.names.push(name);
        }
    }
    parsed
}

/// A person's name as it is shown: the given names, then the family name.
#[must_use]
pub fn full_name(first_name: &str, last_name: Option<&str>) -> String {
    format!("{first_name} {}", last_name.unwrap_or_default())
        .trim_matches(is_js_space)
        .to_owned()
}

/// A person's name for telling whether two records are the same person: no case, one space.
#[must_use]
pub fn person_key(first_name: &str, last_name: &str) -> String {
    collapse_spaces(&format!("{first_name} {last_name}")).to_lowercase()
}

/// One unit of a name as the collation sees it.
#[derive(Debug, PartialEq, Eq)]
enum Piece {
    /// A character, ranked `(major, minor)`.
    Char(u32, u32),
    /// A run of digits, compared as a number (without leading zeros).
    Number(String),
}

fn rank_of(code: u32) -> Option<u32> {
    RANKS
        .binary_search_by_key(&code, |&(c, _)| c)
        .ok()
        .and_then(|i| RANKS.get(i))
        .map(|&(_, r)| u32::from(r))
}

fn folded(c: char) -> Option<char> {
    if c.is_ascii() {
        return Some(c.to_ascii_lowercase());
    }
    FOLDS
        .binary_search_by_key(&(c as u32), |&(code, _)| code)
        .ok()
        .and_then(|i| FOLDS.get(i))
        .map(|&(_, ascii)| ascii)
}

fn digits_rank() -> u32 {
    u32::from(DIGIT_RANK) * 2
}

/// The pieces of one character: usually one, two for a letter the collation reads as two.
fn push_char(c: char, digits: &mut String, out: &mut Vec<Piece>) {
    let flush = |digits: &mut String, out: &mut Vec<Piece>| {
        if !digits.is_empty() {
            out.push(Piece::Number(digits.trim_start_matches('0').to_owned()));
            digits.clear();
        }
    };
    if let Some(&(_, two)) = EXPANSIONS
        .binary_search_by_key(&(c as u32), |&(code, _)| code)
        .ok()
        .and_then(|i| EXPANSIONS.get(i))
    {
        flush(digits, out);
        for letter in two.chars() {
            out.push(Piece::Char(rank_of(letter as u32).unwrap_or(0) * 2, 0));
        }
        return;
    }
    if let Some(d) = folded(c) {
        if d.is_ascii_digit() {
            digits.push(d);
        } else {
            flush(digits, out);
            out.push(Piece::Char(rank_of(d as u32).unwrap_or(0) * 2, 0));
        }
        return;
    }
    flush(digits, out);
    if let Some(rank) = rank_of(c as u32) {
        out.push(Piece::Char(rank * 2, 0));
    } else if c.is_alphabetic() {
        // A letter the table does not know sorts after Latin, by code point.
        out.push(Piece::Char(u32::from(LAST_RANK) * 2 + 2, c as u32));
    } else {
        // Any other symbol sorts just before the digits, by code point.
        out.push(Piece::Char(digits_rank().saturating_sub(1), c as u32));
    }
}

fn pieces(text: &str) -> Vec<Piece> {
    let mut out = Vec::new();
    let mut digits = String::new();
    for c in text.chars().filter(|c| !c.is_control()) {
        push_char(c, &mut digits, &mut out); // control characters are completely ignorable
    }
    if !digits.is_empty() {
        out.push(Piece::Number(digits.trim_start_matches('0').to_owned()));
    }
    out
}

fn rank(piece: &Piece) -> (u32, u32) {
    match piece {
        Piece::Char(major, minor) => (*major, *minor),
        Piece::Number(_) => (digits_rank(), 0),
    }
}

/// Orders names the way a person reads them: ignoring case and accents, digit runs by value, space
/// and punctuation before digits before letters. Equal-looking names compare `Equal`.
///
/// # Differs from the legacy
///
/// The legacy asks ICU, which orders every script. The tables here are generated from the legacy's own
/// runtime (`parity/gen/collation-data.ts`) and cover ASCII, Latin letters with accents, ligatures,
/// fullwidth forms, and the punctuation and symbols that sort before digits. Letters of other scripts
/// sort after Latin by code point; that matches ICU for the scripts the parity suite draws from
/// (Greek, Cyrillic, CJK) and is not claimed for scripts with their own tailoring.
#[must_use]
pub fn compare_names(a: &str, b: &str) -> Ordering {
    let (left, right) = (pieces(a), pieces(b));
    for (x, y) in left.iter().zip(&right) {
        let ordering = match (x, y) {
            (Piece::Number(m), Piece::Number(n)) => m.len().cmp(&n.len()).then_with(|| m.cmp(n)),
            _ => rank(x).cmp(&rank(y)),
        };
        if ordering != Ordering::Equal {
            return ordering;
        }
    }
    left.len().cmp(&right.len())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_are_cleaned_deduplicated_and_measured_in_utf16_units() {
        let parsed = parse_names(
            &[
                "  Class\t5 ",
                "class 5",
                "",
                "   ",
                "A😀",
                "x".repeat(41).as_str(),
            ],
            3,
        );
        assert_eq!(parsed.names, ["A😀"]);
        // Length is judged before duplicates, so both spellings of a too-long name are reported.
        assert_eq!(
            parsed.too_long,
            ["Class 5".to_owned(), "class 5".to_owned(), "x".repeat(41)]
        );
        let split = split_names("a,, b;\nc\n\n");
        assert_eq!(split, ["a", "", " b", "", "c", "", ""]);
    }

    #[test]
    fn people_are_keyed_and_shown_the_way_the_legacy_did() {
        assert_eq!(person_key("  Asha ", "  K  Rao"), "asha k rao");
        assert_eq!(full_name("Asha", None), "Asha");
        assert_eq!(full_name("Asha", Some("Rao")), "Asha Rao");
        assert_eq!(full_name("Asha", Some("")), "Asha");
    }

    #[test]
    fn the_obvious_orders() {
        for (a, b) in [
            ("Class 2", "Class 10"),
            ("A", "B"),
            ("a", "B"),
            ("1", "a"),
            ("a b", "ab"),
            ("a-b", "a.b"),
            ("é", "f"),
            ("z", "α"),
        ] {
            assert_eq!(compare_names(a, b), Ordering::Less, "{a} < {b}");
            assert_eq!(compare_names(b, a), Ordering::Greater, "{b} > {a}");
        }
        for (a, b) in [("a", "A"), ("é", "e"), ("01", "1"), ("Ａ", "a"), ("", "")] {
            assert_eq!(compare_names(a, b), Ordering::Equal, "{a} = {b}");
        }
    }
}
