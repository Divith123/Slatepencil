//! Small readings of text as JavaScript reads it, which the rules ported from the legacy depend on.

use domain_core::text::is_js_space;

/// `text.length`: UTF-16 code units, not characters.
///
/// ```
/// use domain_operations::js::len;
///
/// assert_eq!(len("ab"), 2);
/// assert_eq!(len("a😀"), 3);
/// ```
#[must_use]
pub fn len(text: &str) -> usize {
    text.encode_utf16().count()
}

/// `text.trim()`.
///
/// ```
/// use domain_operations::js::trim;
///
/// assert_eq!(trim("\u{a0} a b\u{2028}"), "a b");
/// ```
#[must_use]
pub fn trim(text: &str) -> &str {
    text.trim_matches(is_js_space)
}
