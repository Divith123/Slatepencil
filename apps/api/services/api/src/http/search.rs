//! Searching a list by what a person typed.

use super::{
    Rule,
    declared::{Check, Declared, Test},
};

/// `q` as `SearchQueryDto` declared it: `@IsOptional() @IsString() @Trim() @MaxLength(80)`.
pub const SEARCH: Declared<'static> = Declared {
    optional: true,
    trim: true,
    number: false,
    checks: &[
        Check::new(Test::IsString),
        Check::said(Test::MaxLength(80), "Search for at most 80 characters."),
    ],
};

/// The `q` rule, for a list's query rules (after its own fields and [`super::PAGE_RULES`]).
pub const SEARCH_RULE: (&str, Rule) = ("q", Rule::Declared(&SEARCH));

/// Escapes what `LIKE` and `ILIKE` treat as special and wraps the text to match anywhere in a
/// value (the legacy `likePattern`).
///
/// ```
/// use api::http::like_pattern;
///
/// assert_eq!(like_pattern("50%_off\\"), "%50\\%\\_off\\\\%");
/// assert_eq!(like_pattern("plain"), "%plain%");
/// ```
#[must_use]
pub fn like_pattern(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 2);
    out.push('%');
    for c in text.chars() {
        if matches!(c, '\\' | '%' | '_') {
            out.push('\\');
        }
        out.push(c);
    }
    out.push('%');
    out
}

/// What the legacy searched for: the text trimmed, cut to 80 UTF-16 units and lowercased
/// (`(q ?? "").trim().slice(0, 80).toLowerCase()`); empty means "no search".
///
/// ```
/// use api::http::search_text;
///
/// assert_eq!(search_text(Some("  The HOBBIT ")), "the hobbit");
/// assert_eq!(search_text(None), "");
/// ```
#[must_use]
pub fn search_text(q: Option<&str>) -> String {
    let trimmed = q
        .unwrap_or_default()
        .trim_matches(domain_core::text::is_js_space);
    domain_core::text::cut_utf16(trimmed, 80).to_lowercase()
}
