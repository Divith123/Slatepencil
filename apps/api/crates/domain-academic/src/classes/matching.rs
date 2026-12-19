//! Finding the class a spreadsheet means by its name, and naming one it mentions that does not
//! exist yet.

use domain_core::text::{collapse_spaces, is_js_space};

/// What matching needs to know about a class.
pub trait MatchableClass {
    /// The class's name.
    fn name(&self) -> &str;
}

impl MatchableClass for &str {
    fn name(&self) -> &str {
        self
    }
}

/// The outcome of looking a typed name up.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Matched<'a, T> {
    /// Exactly one class fits.
    One(&'a T),
    /// None fits; `ambiguous` is true when more than one would have.
    None {
        /// More than one class ends in that number.
        ambiguous: bool,
    },
}

fn all_digits(text: &str) -> bool {
    !text.is_empty() && text.bytes().all(|b| b.is_ascii_digit())
}

/// A number the way JavaScript prints it: no leading zeros, and large ones rounded to what a double
/// holds (`12345678901234567890` prints as `12345678901234567000`).
fn js_integer(digits: &str) -> String {
    digits
        .parse::<f64>()
        .map_or_else(|_| digits.to_owned(), |n| format!("{n}"))
}

/// Finds the class a spreadsheet means by its name. An exact name matches whatever the case; a bare
/// number (`"5"`; `"V"` is not guessed) matches the one class whose name ends in that number, so
/// `"5"` finds `"Class 5"` or `"Grade 5"` but not when two classes would fit.
///
/// # Differs from the legacy
///
/// A bare number of more than 15 digits is never matched by suffix (the legacy turned it into a
/// rounded double and built a regular expression from that).
///
/// ```
/// use domain_academic::classes::{match_class, Matched};
///
/// let classes = ["Class 5", "Class 6", "Grade 6"];
/// assert_eq!(match_class("class 5", &classes), Matched::One(&"Class 5"));
/// assert_eq!(match_class("5", &classes), Matched::One(&"Class 5"));
/// assert_eq!(match_class("6", &classes), Matched::None { ambiguous: true });
/// ```
#[must_use]
pub fn match_class<'a, T: MatchableClass>(input: &str, classes: &'a [T]) -> Matched<'a, T> {
    let wanted = collapse_spaces(input).to_lowercase();
    if wanted.is_empty() {
        return Matched::None { ambiguous: false };
    }
    if let Some(exact) = classes.iter().find(|c| c.name().to_lowercase() == wanted) {
        return Matched::One(exact);
    }
    if all_digits(&wanted) && wanted.len() <= 15 {
        let number = js_integer(&wanted);
        let numbered: Vec<&T> = classes
            .iter()
            .filter(|c| ends_with_number(c.name().trim_matches(is_js_space), &number))
            .collect();
        return match numbered.as_slice() {
            [only] => Matched::One(only),
            many => Matched::None {
                ambiguous: many.len() > 1,
            },
        };
    }
    Matched::None { ambiguous: false }
}

/// `(?:^|\s)<number>$`: the name ends with the number, at the start or after whitespace.
fn ends_with_number(name: &str, number: &str) -> bool {
    name.strip_suffix(number)
        .is_some_and(|before| before.chars().next_back().is_none_or(is_js_space))
}

/// The name to give a class that a spreadsheet mentions but the institution does not have yet. A
/// bare number takes the institution's own way of writing classes, so `"9"` becomes `"Class 9"`
/// where the other classes are `"Class 5"` and `"Class 6"`, and `"Grade 9"` where they are grades.
/// Anything else is kept as typed.
///
/// ```
/// use domain_academic::classes::name_for_new_class;
///
/// assert_eq!(name_for_new_class("9", &["Grade 5", "Grade 6", "Class 1"]), "Grade 9");
/// assert_eq!(name_for_new_class("9", &[] as &[&str]), "Class 9");
/// assert_eq!(name_for_new_class("  Nursery ", &["Grade 5"]), "Nursery");
/// ```
#[must_use]
pub fn name_for_new_class<T: MatchableClass>(input: &str, classes: &[T]) -> String {
    let typed = collapse_spaces(input);
    if !all_digits(&typed) {
        return typed;
    }
    // Count the prefixes the numbered names share, remembering the order they were first seen in.
    let mut counts: Vec<(String, usize)> = Vec::new();
    for class in classes {
        let name = class.name().trim_matches(is_js_space);
        let without_digits = name.trim_end_matches(|c: char| c.is_ascii_digit());
        if without_digits.len() == name.len() {
            continue;
        }
        let prefix = without_digits.trim_end_matches(is_js_space);
        if prefix.is_empty() {
            continue;
        }
        match counts.iter_mut().find(|(p, _)| p == prefix) {
            Some((_, n)) => *n += 1,
            None => counts.push((prefix.to_owned(), 1)),
        }
    }
    // The most common; of equal counts, the one seen first (a stable sort keeps insertion order).
    let common = counts
        .iter()
        .fold(None::<&(String, usize)>, |best, entry| match best {
            Some(b) if b.1 >= entry.1 => Some(b),
            _ => Some(entry),
        });
    format!(
        "{} {}",
        common.map_or("Class", |(prefix, _)| prefix.as_str()),
        js_integer(&typed)
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_bare_number_matches_only_a_name_that_ends_with_it() {
        let classes = ["Class 15", "Class 5", "Class 50", "Nursery 5A"];
        assert_eq!(match_class("5", &classes), Matched::One(&"Class 5"));
        assert_eq!(match_class("05", &classes), Matched::One(&"Class 5"));
        assert_eq!(
            match_class("1", &classes),
            Matched::None { ambiguous: false }
        );
        assert_eq!(
            match_class("", &classes),
            Matched::None { ambiguous: false }
        );
        assert_eq!(
            match_class("V", &classes),
            Matched::None { ambiguous: false }
        );
    }

    #[test]
    fn long_numbers_print_the_way_javascript_prints_them() {
        assert_eq!(js_integer("007"), "7");
        assert_eq!(js_integer("12345678901234567890"), "12345678901234567000");
        assert_eq!(
            name_for_new_class("12345678901234567890", &["Class 1"]),
            "Class 12345678901234567000"
        );
    }

    #[test]
    fn ties_go_to_the_first_prefix_seen() {
        assert_eq!(name_for_new_class("3", &["Grade 1", "Class 1"]), "Grade 3");
        assert_eq!(
            name_for_new_class("3", &["Grade 1", "Class 1", "Class 2"]),
            "Class 3"
        );
        assert_eq!(
            name_for_new_class("3", &["5", "  7"]),
            "Class 3",
            "a bare number has no prefix to learn from"
        );
    }
}
