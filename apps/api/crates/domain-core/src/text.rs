//! Text a person typed, made safe to store: JavaScript's idea of whitespace, collapsed and trimmed,
//! and cut to a length counted the way the legacy API counted it.

/// JavaScript's `\s`: the characters `/\s+/g` matched in the legacy code.
///
/// This is not [`char::is_whitespace`]: JavaScript includes U+FEFF and leaves out U+0085.
///
/// ```
/// use domain_core::text::is_js_space;
///
/// assert!(is_js_space('\u{a0}') && is_js_space('\u{feff}'));
/// assert!(!is_js_space('\u{85}'));
/// ```
#[must_use]
pub fn is_js_space(c: char) -> bool {
    matches!(
        c,
        '\t' | '\n' | '\u{b}' | '\u{c}' | '\r' | ' ' | '\u{a0}' | '\u{1680}' | '\u{2000}'
            ..='\u{200a}'
                | '\u{2028}'
                | '\u{2029}'
                | '\u{202f}'
                | '\u{205f}'
                | '\u{3000}'
                | '\u{feff}'
    )
}

/// Collapses every run of whitespace to one space, trims the ends and keeps at most `max_len`
/// UTF-16 code units, which is how the legacy `cleanText` measured length (`String#slice`).
///
/// # Differs from the legacy
///
/// `slice` could cut a surrogate pair in half and leave a lone surrogate, which is not valid text.
/// Here a character that would not fit whole is dropped.
///
/// ```
/// use domain_core::text::clean_text;
///
/// assert_eq!(clean_text("  Rahul \n\t Kumar  ", 80), "Rahul Kumar");
/// assert_eq!(clean_text("abcdef", 3), "abc");
/// assert_eq!(clean_text("a😀", 2), "a"); // 😀 is two UTF-16 units; only one is left
/// assert_eq!(clean_text("   ", 5), "");
/// assert_eq!(clean_text("ab cd", 3), "ab "); // cut after the trim, as the legacy does
/// ```
#[must_use]
pub fn clean_text(input: &str, max_len: usize) -> String {
    // The cut comes after the trim, as in the legacy, so a value cut just after a separating space
    // keeps that space.
    cut_utf16(&collapse_spaces(input), max_len)
}

/// Keeps at most `max_len` UTF-16 code units of `input` (`String#slice(0, max_len)`).
///
/// # Differs from the legacy
///
/// `slice` could cut a surrogate pair in half; here a character that would not fit whole is dropped.
///
/// ```
/// use domain_core::text::cut_utf16;
///
/// assert_eq!(cut_utf16("abcdef", 3), "abc");
/// assert_eq!(cut_utf16("a😀b", 2), "a");
/// assert_eq!(cut_utf16("a😀b", 3), "a😀");
/// ```
#[must_use]
pub fn cut_utf16(input: &str, max_len: usize) -> String {
    let mut units = 0;
    input
        .chars()
        .take_while(|c| {
            units += c.len_utf16();
            units <= max_len
        })
        .collect()
}

/// Collapses every run of whitespace to one space and trims the ends (`replace(/\s+/g, " ").trim()`).
///
/// ```
/// use domain_core::text::collapse_spaces;
///
/// assert_eq!(collapse_spaces("  Rahul \n\t Kumar  "), "Rahul Kumar");
/// ```
#[must_use]
pub fn collapse_spaces(input: &str) -> String {
    let mut collapsed = String::with_capacity(input.len());
    let mut pending_space = false;
    for c in input.chars() {
        if is_js_space(c) {
            pending_space = !collapsed.is_empty();
        } else {
            if pending_space {
                collapsed.push(' ');
                pending_space = false;
            }
            collapsed.push(c);
        }
    }
    collapsed
}

/// JavaScript's `Number(text)` for a text with its whitespace already trimmed; `None` is `NaN`.
/// The empty text is `Some(0.0)`, as in JavaScript.
///
/// ```
/// use domain_core::text::js_number;
///
/// assert_eq!(js_number("12.5"), Some(12.5));
/// assert_eq!(js_number("0x10"), Some(16.0));
/// assert_eq!(js_number(""), Some(0.0));
/// assert_eq!(js_number("1_000"), None);
/// ```
#[must_use]
///
/// Decimal numbers (with a sign, a fraction or an exponent) parse as usual. `0x`, `0o` and `0b` read
/// the digits after them in that base and allow no sign. Words such as `inf` and `nan`, which Rust
/// accepts, are `NaN` here, as they are in JavaScript (only `Infinity` is a number there, and it is
/// not finite either way).
#[allow(clippy::cast_precision_loss)] // beyond 2^53 JavaScript rounds the same way
pub fn js_number(text: &str) -> Option<f64> {
    if text.is_empty() {
        return Some(0.0);
    }
    let lower = text.to_ascii_lowercase();
    for (prefix, base) in [("0x", 16), ("0o", 8), ("0b", 2)] {
        if let Some(digits) = lower.strip_prefix(prefix) {
            let clean = !digits.is_empty() && digits.bytes().all(|b| b.is_ascii_alphanumeric());
            return if clean {
                u64::from_str_radix(digits, base).ok().map(|n| n as f64)
            } else {
                None
            };
        }
    }
    let numeric = text
        .bytes()
        .all(|b| b.is_ascii_digit() || matches!(b, b'+' | b'-' | b'.' | b'e' | b'E'));
    if numeric {
        text.parse::<f64>().ok()
    } else {
        None
    }
}

/// Doubles every brace so text a person typed is never read as a `{concept}` placeholder when it is
/// stored inside a template (the legacy `escapeBraces`).
///
/// ```
/// use domain_core::text::escape_braces;
///
/// assert_eq!(escape_braces("a {b} c"), "a {{b}} c");
/// assert_eq!(escape_braces("plain"), "plain");
/// ```
#[must_use]
pub fn escape_braces(text: &str) -> String {
    text.replace('{', "{{").replace('}', "}}")
}
