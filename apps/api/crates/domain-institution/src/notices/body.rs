//! Tidying the text of a notice.

use domain_core::text::{cut_utf16, is_js_space};

/// JavaScript's `[^\S\n]`: whitespace that is not a line feed.
fn is_blank(c: char) -> bool {
    is_js_space(c) && c != '\n'
}

/// Where `$` matches in a multi-line JavaScript pattern: before a line terminator or at the end.
fn ends_line(chars: &[char], at: usize) -> bool {
    chars
        .get(at)
        .is_none_or(|c| matches!(c, '\n' | '\r' | '\u{2028}' | '\u{2029}'))
}

/// `/\r\n?/g` replaced by a line feed.
fn unify_breaks(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut chars = input.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\r' {
            if chars.peek() == Some(&'\n') {
                chars.next();
            }
            out.push('\n');
        } else {
            out.push(c);
        }
    }
    out
}

/// `/[^\S\n]+$/gm` replaced by nothing: the blanks at the end of every line.
fn strip_trailing_blanks(input: &str) -> String {
    let chars: Vec<char> = input.chars().collect();
    let mut out = String::with_capacity(input.len());
    let mut at = 0;
    while let Some(&c) = chars.get(at) {
        if is_blank(c) {
            let mut end = at;
            while chars.get(end).is_some_and(|&b| is_blank(b)) {
                end += 1;
            }
            // The pattern is greedy and gives back one blank at a time until a line ends there.
            if let Some(cut) = (at + 1..=end).rev().find(|&j| ends_line(&chars, j)) {
                at = cut;
                continue;
            }
        }
        out.push(c);
        at += 1;
    }
    out
}

/// `/\n{3,}/g` replaced by two line feeds.
fn squeeze_blank_lines(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut run = 0usize;
    for c in input.chars() {
        if c == '\n' {
            run += 1;
            continue;
        }
        out.push_str(&"\n".repeat(if run >= 3 { 2 } else { run }));
        run = 0;
        out.push(c);
    }
    out.push_str(&"\n".repeat(if run >= 3 { 2 } else { run }));
    out
}

/// Tidies the text of a notice without flattening it: line breaks stay, so paragraphs and lists
/// survive, but trailing spaces go, runs of blank lines shrink to one, and the ends are trimmed.
/// At most `max_len` UTF-16 units are kept.
///
/// # Differs from the legacy
///
/// `slice` could cut a surrogate pair in half; here a character that would not fit whole is
/// dropped (see [`cut_utf16`]).
///
/// ```
/// use domain_institution::notices::clean_body;
///
/// assert_eq!(clean_body("One   \n\n\n\n\nTwo  \n", 500), "One\n\nTwo");
/// assert_eq!(clean_body("a\r\nb\rc", 500), "a\nb\nc");
/// assert_eq!(clean_body("abcdefgh", 3), "abc");
/// ```
#[must_use]
pub fn clean_body(input: &str, max_len: usize) -> String {
    let tidy = squeeze_blank_lines(&strip_trailing_blanks(&unify_breaks(input)));
    cut_utf16(tidy.trim_matches(is_js_space), max_len)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_paragraphs_and_lists() {
        assert_eq!(
            clean_body(
                "Dear parents,\n\nSchool is closed.\n- Monday\n- Tuesday",
                500
            ),
            "Dear parents,\n\nSchool is closed.\n- Monday\n- Tuesday"
        );
    }

    #[test]
    fn drops_trailing_spaces_and_shrinks_blank_lines() {
        assert_eq!(clean_body("One   \n\n\n\n\nTwo  \n", 500), "One\n\nTwo");
    }

    #[test]
    fn unifies_line_breaks() {
        assert_eq!(clean_body("a\r\nb\rc", 500), "a\nb\nc");
    }

    #[test]
    fn trims_and_cuts() {
        assert_eq!(clean_body("   hello   ", 500), "hello");
        assert_eq!(clean_body("abcdefgh", 3), "abc");
    }

    #[test]
    fn a_line_separator_ends_a_line_for_the_pattern() {
        assert_eq!(clean_body("a \u{2028}b", 500), "a\u{2028}b");
    }
}
