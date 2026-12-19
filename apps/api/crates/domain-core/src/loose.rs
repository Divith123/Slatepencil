//! Reading the loose text people type or paste from a spreadsheet: dates, phone numbers, addresses.
//!
//! Each reader returns the clean value, [`Reading::Blank`] for "left empty", or
//! [`Reading::Unreadable`] for "filled in but not understood", so a caller can tell an empty cell
//! from a wrong one.

use crate::text::is_js_space;

/// What a reader made of a field.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Reading<T> {
    /// Left empty.
    Blank,
    /// Understood.
    Value(T),
    /// Present, but not understood.
    Unreadable,
}

const MIN_YEAR: i64 = 1900;

fn is_real_date(year: i64, month: i64, day: i64, current_year: i64) -> bool {
    if year < MIN_YEAR || year > current_year + 1 || !(1..=12).contains(&month) {
        return false;
    }
    let leap = (year % 4 == 0 && year % 100 != 0) || year % 400 == 0;
    let days = match month {
        2 if leap => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    };
    (1..=days).contains(&day)
}

fn digits(text: &str) -> Option<i64> {
    if text.is_empty() || !text.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    text.parse().ok()
}

/// A calendar date as `YYYY-MM-DD`. Accepts that form (optionally followed by `T` or a space and
/// anything on the same line) and the day-first forms with `/`, `-` or `.` (`05/03/2014`), which is
/// how Indian schools write dates. A two-digit year is not guessed at. `current_year` bounds the
/// latest year at next year.
///
/// ```
/// use domain_core::loose::{Reading, parse_date};
///
/// assert_eq!(parse_date("05/03/2014", 2026), Reading::Value("2014-03-05".into()));
/// assert_eq!(parse_date("2014-3-5", 2026), Reading::Value("2014-03-05".into()));
/// assert_eq!(parse_date("  ", 2026), Reading::Blank);
/// assert_eq!(parse_date("31/02/2014", 2026), Reading::Unreadable);
/// ```
#[must_use]
pub fn parse_date(input: &str, current_year: i64) -> Reading<String> {
    let text = input.trim_matches(is_js_space);
    if text.is_empty() {
        return Reading::Blank;
    }
    let shown = |y: i64, m: i64, d: i64| {
        if is_real_date(y, m, d, current_year) {
            Reading::Value(format!("{y}-{m:02}-{d:02}"))
        } else {
            Reading::Unreadable
        }
    };
    // ISO form: four digits, one or two, one or two, then optionally `T` or a space and a rest
    // that stays on one line.
    let parts: Vec<&str> = text.splitn(3, '-').collect();
    if let [year, month, rest] = parts.as_slice() {
        let day_len = rest.bytes().take_while(u8::is_ascii_digit).count().min(2);
        let (day, tail) = rest.split_at(day_len);
        let tail_ok = tail.is_empty() || (tail.starts_with(['T', ' ']) && !tail.contains('\n'));
        if year.len() == 4
            && (1..=2).contains(&month.len())
            && !day.is_empty()
            && tail_ok
            && let (Some(y), Some(m), Some(d)) = (digits(year), digits(month), digits(day))
        {
            return shown(y, m, d);
        }
    }
    let pieces: Vec<&str> = text.split(['/', '.', '-']).collect();
    let separators = text
        .chars()
        .filter(|c| matches!(c, '/' | '.' | '-'))
        .count();
    if let [day, month, year] = pieces.as_slice()
        && separators == 2
        && (1..=2).contains(&day.len())
        && (1..=2).contains(&month.len())
        && year.len() == 4
        && let (Some(d), Some(m), Some(y)) = (digits(day), digits(month), digits(year))
    {
        return shown(y, m, d);
    }
    Reading::Unreadable
}

/// What people type as a phone number, reduced to its digits (and a leading `+`); 7 to 15 digits.
///
/// ```
/// use domain_core::loose::{Reading, parse_phone};
///
/// assert_eq!(parse_phone("+91 98765-43210"), Reading::Value("+919876543210".into()));
/// assert_eq!(parse_phone("(044) 2345 6789"), Reading::Value("04423456789".into()));
/// assert_eq!(parse_phone(""), Reading::Blank);
/// assert_eq!(parse_phone("12345"), Reading::Unreadable);
/// ```
#[must_use]
pub fn parse_phone(input: &str) -> Reading<String> {
    let text = input.trim_matches(is_js_space);
    if text.is_empty() {
        return Reading::Blank;
    }
    let digits: String = text.chars().filter(char::is_ascii_digit).collect();
    if !(7..=15).contains(&digits.len()) {
        return Reading::Unreadable;
    }
    Reading::Value(if text.starts_with('+') {
        format!("+{digits}")
    } else {
        digits
    })
}

/// Whether text that is already trimmed and lower-cased is shaped like an email address: no spaces,
/// one `@`, and a dot in the domain followed by at least two more characters (counted as UTF-16
/// units, as JavaScript counts them).
#[must_use]
pub fn is_email(text: &str) -> bool {
    if text.encode_utf16().count() > 254 {
        return false;
    }
    let ok = |c: char| !is_js_space(c) && c != '@';
    let mut parts = text.splitn(2, '@');
    let (Some(local), Some(domain)) = (parts.next(), parts.next()) else {
        return false;
    };
    if local.is_empty() || !local.chars().all(ok) || !domain.chars().all(ok) {
        return false;
    }
    let chars: Vec<(usize, char)> = domain.char_indices().collect();
    chars.iter().enumerate().any(|(i, (at, c))| {
        *c == '.'
            && i >= 1
            && domain
                .get(at + 1..)
                .is_some_and(|tail| tail.encode_utf16().count() >= 2)
    })
}

/// An email address, lower-cased and trimmed.
///
/// ```
/// use domain_core::loose::{Reading, parse_email};
///
/// assert_eq!(parse_email("  Asha@Example.COM "), Reading::Value("asha@example.com".into()));
/// assert_eq!(parse_email("asha@example"), Reading::Unreadable);
/// assert_eq!(parse_email(""), Reading::Blank);
/// ```
#[must_use]
pub fn parse_email(input: &str) -> Reading<String> {
    let text = input.trim_matches(is_js_space).to_lowercase();
    if text.is_empty() {
        return Reading::Blank;
    }
    if is_email(&text) {
        Reading::Value(text)
    } else {
        Reading::Unreadable
    }
}
