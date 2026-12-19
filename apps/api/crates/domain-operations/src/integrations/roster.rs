//! The `filter` of a `OneRoster` request. The standard lets a filter name any field; this one
//! answers the two a sync needs, `dateLastModified` (to ask only for what changed since the last
//! run) and `status`, joined with `AND`. Anything else is refused by name rather than ignored,
//! because a filter that is silently dropped returns the whole roster to a system that asked for
//! part of it.
//!
//! ```
//! use domain_operations::integrations::roster::read_filter;
//!
//! let filter = read_filter(Some("dateLastModified>'2020-01-01T00:00:00Z' AND status='active'")).unwrap();
//! assert_eq!(filter.after.unwrap().at_ms, 1_577_836_800_000);
//! assert!(read_filter(Some("name='x'")).is_err());
//! ```

use domain_core::text::is_js_space;
use serde_json::{Value, json};

/// One end of the span of modification times a request asks for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Bound {
    /// Milliseconds since 1970-01-01T00:00:00Z.
    pub at_ms: i64,
    /// Whether a record changed at exactly that moment passes.
    pub inclusive: bool,
}

/// What a request says about whether a record is still in use.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StatusFilter {
    /// `active` or `tobedeleted`.
    pub is: &'static str,
    /// The filter was `!=`.
    pub not: bool,
}

/// What a roster request narrows by.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct RosterFilter {
    /// Changed after this.
    pub after: Option<Bound>,
    /// Changed before this.
    pub before: Option<Bound>,
    /// Still in use, or not.
    pub status: Option<StatusFilter>,
}

fn days_from_civil(year: i64, month: i64, day: i64) -> i64 {
    let y = if month <= 2 { year - 1 } else { year };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let mp = (month + 9) % 12;
    let doy = (153 * mp + 2) / 5 + day - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

fn civil_from_days(days: i64) -> (i64, i64, i64) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    (yoe + era * 400 + i64::from(month <= 2), month, day)
}

/// A moment as `Date.prototype.toISOString` writes it.
///
/// ```
/// use domain_operations::integrations::roster::iso;
///
/// assert_eq!(iso(1_577_836_800_123), "2020-01-01T00:00:00.123Z");
/// ```
#[must_use]
pub fn iso(ms: i64) -> String {
    let days = ms.div_euclid(86_400_000);
    let rest = ms.rem_euclid(86_400_000);
    let (y, m, d) = civil_from_days(days);
    format!(
        "{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}.{:03}Z",
        rest / 3_600_000,
        rest / 60_000 % 60,
        rest / 1000 % 60,
        rest % 1000
    )
}

struct Scan<'a> {
    bytes: &'a [u8],
    at: usize,
}

impl Scan<'_> {
    fn digits(&mut self, n: usize) -> Option<i64> {
        let part = self.bytes.get(self.at..self.at + n)?;
        if !part.iter().all(u8::is_ascii_digit) {
            return None;
        }
        self.at += n;
        part.iter()
            .try_fold(0_i64, |acc, d| Some(acc * 10 + i64::from(d - b'0')))
    }

    fn eat(&mut self, byte: u8) -> bool {
        if self.bytes.get(self.at) == Some(&byte) {
            self.at += 1;
            true
        } else {
            false
        }
    }
}

/// A date and time as JavaScript's `new Date(text)` reads the ISO 8601 forms (`YYYY`, `YYYY-MM`,
/// `YYYY-MM-DD`, each optionally followed by `THH:mm`, `:ss`, `.sss` and `Z` or `±HH:mm`), in
/// milliseconds since 1970. A form without a zone is read as UTC.
///
/// # Differs from the legacy
///
/// `new Date` also accepts a long tail of non-ISO spellings ("Jan 1 2020", "2020/01/01") that are
/// up to the JavaScript engine. Only ISO 8601 is accepted here.
fn parse_moment(text: &str) -> Option<i64> {
    let mut s = Scan {
        bytes: text.as_bytes(),
        at: 0,
    };
    let year = s.digits(4)?;
    let (mut month, mut day) = (1, 1);
    if s.eat(b'-') {
        month = s.digits(2)?;
        if s.eat(b'-') {
            day = s.digits(2)?;
        }
    }
    if !(1..=12).contains(&month) || !(1..=31).contains(&day) {
        return None;
    }
    let (mut hour, mut minute, mut second, mut milli, mut offset) = (0, 0, 0, 0, 0);
    if s.eat(b'T') {
        hour = s.digits(2)?;
        if !s.eat(b':') {
            return None;
        }
        minute = s.digits(2)?;
        if s.eat(b':') {
            second = s.digits(2)?;
            if s.eat(b'.') {
                let start = s.at;
                while s.bytes.get(s.at).is_some_and(u8::is_ascii_digit) {
                    s.at += 1;
                }
                let fraction = text.get(start..s.at)?;
                if fraction.is_empty() {
                    return None;
                }
                let padded = format!("{fraction:0<3}");
                milli = padded.get(..3)?.parse().ok()?;
            }
        }
        if hour > 24
            || minute > 59
            || second > 59
            || (hour == 24 && (minute, second, milli) != (0, 0, 0))
        {
            return None;
        }
        if s.eat(b'Z') {
            offset = 0;
        } else if let Some(&sign) = s.bytes.get(s.at).filter(|b| matches!(b, b'+' | b'-')) {
            s.at += 1;
            let h = s.digits(2)?;
            s.eat(b':');
            let m = s.digits(2)?;
            if h > 23 || m > 59 {
                return None;
            }
            offset = if sign == b'+' { 1 } else { -1 } * (h * 60 + m);
        }
    } else if s.at != s.bytes.len() {
        return None;
    }
    if s.at != s.bytes.len() {
        return None;
    }
    let days = days_from_civil(year, month, 1) + day - 1;
    Some(days * 86_400_000 + (hour * 3600 + minute * 60 + second) * 1000 + milli - offset * 60_000)
}

/// Splits on `\s+AND\s+`, ignoring case.
fn clauses(text: &str) -> Vec<&str> {
    let chars: Vec<(usize, char)> = text.char_indices().collect();
    let mut out = Vec::new();
    let (mut start, mut i) = (0, 0);
    while i < chars.len() {
        if let Some(&(from, c)) = chars.get(i)
            && is_js_space(c)
        {
            let mut j = i;
            while chars.get(j).is_some_and(|&(_, c)| is_js_space(c)) {
                j += 1;
            }
            let word: String = chars
                .get(j..j + 3)
                .map_or_default(|w| w.iter().map(|&(_, c)| c).collect());
            let after = chars.get(j + 3).map(|&(_, c)| c);
            if word.eq_ignore_ascii_case("and") && after.is_some_and(is_js_space) {
                let mut k = j + 3;
                while chars.get(k).is_some_and(|&(_, c)| is_js_space(c)) {
                    k += 1;
                }
                out.push(text.get(start..from).unwrap_or_default());
                start = chars.get(k).map_or(text.len(), |&(at, _)| at);
                i = k;
                continue;
            }
            i = j;
            continue;
        }
        i += 1;
    }
    out.push(text.get(start..).unwrap_or_default());
    out
}

/// `dateLastModified (>=|<=|>|<) 'value'`.
fn modified(clause: &str) -> Option<(&str, &str)> {
    let rest = clause.strip_prefix("dateLastModified")?;
    let rest = rest.trim_start_matches(is_js_space);
    let (operator, rest) = [">=", "<=", ">", "<"]
        .iter()
        .find_map(|op| rest.strip_prefix(op).map(|r| (*op, r)))?;
    let rest = rest.trim_start_matches(is_js_space).strip_prefix('\'')?;
    let value = rest.strip_suffix('\'')?;
    (!value.is_empty() && !value.contains('\'')).then_some((operator, value))
}

/// `status (!=|=) 'active|tobedeleted'`.
fn status(clause: &str) -> Option<StatusFilter> {
    let rest = clause
        .strip_prefix("status")?
        .trim_start_matches(is_js_space);
    let (not, rest) = rest
        .strip_prefix("!=")
        .map(|r| (true, r))
        .or_else(|| rest.strip_prefix('=').map(|r| (false, r)))?;
    let word = rest
        .trim_start_matches(is_js_space)
        .strip_prefix('\'')?
        .strip_suffix('\'')?;
    let is = match word {
        "active" => "active",
        "tobedeleted" => "tobedeleted",
        _ => return None,
    };
    Some(StatusFilter { is, not })
}

/// Reads the `filter` parameter.
///
/// # Errors
///
/// The sentence that says what is wrong: a value that is not a date and time, or a clause that
/// names a field this API cannot filter by.
pub fn read_filter(text: Option<&str>) -> Result<RosterFilter, String> {
    let mut filter = RosterFilter::default();
    let Some(text) = text.filter(|t| !t.trim_matches(is_js_space).is_empty()) else {
        return Ok(filter);
    };
    for clause in clauses(text) {
        let clause = clause.trim_matches(is_js_space);
        if let Some((operator, raw)) = modified(clause) {
            let at_ms =
                parse_moment(raw).ok_or_else(|| format!("\"{raw}\" is not a date and time."))?;
            let bound = Bound {
                at_ms,
                inclusive: operator.ends_with('='),
            };
            if operator.starts_with('>') {
                filter.after = Some(bound);
            } else {
                filter.before = Some(bound);
            }
        } else if let Some(one) = status(clause) {
            filter.status = Some(one);
        } else {
            return Err(format!(
                "This API can filter only by dateLastModified and status. \"{clause}\" is neither."
            ));
        }
    }
    Ok(filter)
}

impl RosterFilter {
    /// The filter as the legacy wrote it out, for the parity test.
    #[must_use]
    pub fn to_json(&self) -> Value {
        let mut out = serde_json::Map::new();
        let bound = |b: &Bound| json!({"at": iso(b.at_ms), "inclusive": b.inclusive});
        if let Some(b) = &self.after {
            out.insert("after".into(), bound(b));
        }
        if let Some(b) = &self.before {
            out.insert("before".into(), bound(b));
        }
        if let Some(s) = &self.status {
            out.insert("status".into(), json!({"is": s.is, "not": s.not}));
        }
        Value::Object(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn moments_are_read_as_the_iso_forms_are() {
        assert_eq!(parse_moment("2020"), Some(1_577_836_800_000));
        assert_eq!(parse_moment("2020-02-30"), parse_moment("2020-03-01"));
        assert_eq!(
            parse_moment("2020-01-01T24:00:00Z"),
            parse_moment("2020-01-02")
        );
        assert_eq!(
            parse_moment("2021-06-30T10:00:00+05:30"),
            parse_moment("2021-06-30T04:30:00Z")
        );
        assert_eq!(parse_moment("2020-13-01"), None);
        assert_eq!(parse_moment("2020-01-01T10"), None);
        assert_eq!(parse_moment("nope"), None);
    }
}
