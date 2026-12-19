//! The fields a certificate's wording may use, and filling them in.

use std::collections::HashMap;

use domain_core::text::is_js_space;

/// A field a wording may use in double braces, such as `{{name}}`.
#[derive(Debug, Clone, Copy)]
pub struct FieldInfo {
    /// The field's name inside the braces.
    pub id: &'static str,
    /// What the field is called in the template editor: a phrase template.
    pub label: &'static str,
    /// Left out of the wording when empty, instead of stopping the certificate being issued.
    pub optional: bool,
}

const fn field(id: &'static str, label: &'static str, optional: bool) -> FieldInfo {
    FieldInfo {
        id,
        label,
        optional,
    }
}

/// Every field a wording may use, in the order the legacy listed them.
pub const CERTIFICATE_FIELDS: [FieldInfo; 12] = [
    field("name", "Full name", false),
    field("idNumber", "{IdNumber}", false),
    field("dateOfBirth", "Date of birth", false),
    field("group", "{Group}", false),
    field("joinedOn", "{JoinDate}", false),
    field("academicYear", "{AcademicYear}", false),
    field("guardianName", "{Guardian}", false),
    field("institution", "Name of the {institution}", false),
    field("issuedOn", "Date of issue", false),
    field("number", "Certificate number", false),
    field("purpose", "Purpose or reason", false),
    field("remarks", "Remarks", true),
];

/// The kinds of certificate a template may be for.
pub const CERTIFICATE_KIND_IDS: [&str; 5] =
    ["enrolment", "transfer", "character", "completion", "letter"];

/// The values a certificate is filled with; a field with no value is left out.
#[derive(Debug, Clone, Default)]
pub struct Values(HashMap<&'static str, String>);

impl Values {
    /// Sets a field. An empty value is the same as none.
    pub fn set(&mut self, name: &'static str, value: impl Into<String>) {
        self.0.insert(name, value.into());
    }

    /// Sets a field when there is a value for it.
    pub fn set_some(&mut self, name: &'static str, value: Option<String>) {
        if let Some(value) = value {
            self.0.insert(name, value);
        }
    }

    /// The value of a field, trimmed; `None` when there is none.
    #[must_use]
    pub fn get(&self, name: &str) -> Option<&str> {
        self.0.get(name).map(|v| v.trim_matches(is_js_space))
    }
}

fn find(name: &str) -> Option<&'static FieldInfo> {
    CERTIFICATE_FIELDS.iter().find(|f| f.id == name)
}

/// One `{{ name }}` found in a text: where it starts and ends (in `char` positions) and the name.
struct Hit {
    start: usize,
    end: usize,
    name: String,
}

/// `/\{\{\s*([A-Za-z]+)\s*\}\}/g`, scanned by hand so `\s` is JavaScript's.
fn hits(chars: &[char]) -> Vec<Hit> {
    let skip = |mut at: usize| {
        while chars.get(at).is_some_and(|c| is_js_space(*c)) {
            at += 1;
        }
        at
    };
    let mut found = Vec::new();
    let mut start = 0;
    while start < chars.len() {
        let matched = (|| {
            if chars.get(start) != Some(&'{') || chars.get(start + 1) != Some(&'{') {
                return None;
            }
            let from = skip(start + 2);
            let mut to = from;
            while chars.get(to).is_some_and(char::is_ascii_alphabetic) {
                to += 1;
            }
            if to == from {
                return None;
            }
            let close = skip(to);
            (chars.get(close) == Some(&'}') && chars.get(close + 1) == Some(&'}')).then(|| Hit {
                start,
                end: close + 2,
                name: chars.get(from..to).unwrap_or_default().iter().collect(),
            })
        })();
        match matched {
            Some(hit) => {
                start = hit.end;
                found.push(hit);
            }
            None => start += 1,
        }
    }
    found
}

fn names_in(text: &str) -> Vec<String> {
    let chars: Vec<char> = text.chars().collect();
    hits(&chars).into_iter().map(|h| h.name).collect()
}

/// The fields a wording uses, each once, in the order they first appear.
///
/// ```
/// use domain_institution::certificates::fields_in;
///
/// assert_eq!(fields_in("{{name}} and {{ number }} and {{name}} and {{nonsense}}"), ["name", "number"]);
/// ```
#[must_use]
pub fn fields_in(text: &str) -> Vec<&'static str> {
    let mut found: Vec<&'static str> = Vec::new();
    for name in names_in(text) {
        if let Some(info) = find(&name)
            && !found.contains(&info.id)
        {
            found.push(info.id);
        }
    }
    found
}

/// Names in double braces that are not fields: typing mistakes, said back to the person.
///
/// ```
/// use domain_institution::certificates::unknown_fields;
///
/// assert_eq!(unknown_fields("{{name}} {{nmae}} {{nmae}}"), ["nmae"]);
/// ```
#[must_use]
pub fn unknown_fields(text: &str) -> Vec<String> {
    let mut found: Vec<String> = Vec::new();
    for name in names_in(text) {
        if find(&name).is_none() && !found.contains(&name) {
            found.push(name);
        }
    }
    found
}

/// The fields a wording needs that have no value, so the certificate cannot be issued yet.
///
/// ```
/// use domain_institution::certificates::{Values, missing_fields};
///
/// let mut values = Values::default();
/// values.set("name", "Asha");
/// assert_eq!(missing_fields("{{name}} {{purpose}} {{remarks}}", &values), ["purpose"]);
/// ```
#[must_use]
pub fn missing_fields(text: &str, values: &Values) -> Vec<&'static str> {
    fields_in(text)
        .into_iter()
        .filter(|id| {
            find(id).is_some_and(|f| !f.optional) && values.get(id).is_none_or(str::is_empty)
        })
        .collect()
}

/// Splits on `/\n\s*\n/`: a line feed, any whitespace, and the last line feed of that whitespace.
fn paragraphs(text: &str) -> Vec<String> {
    let chars: Vec<char> = text.chars().collect();
    let mut out = Vec::new();
    let (mut from, mut at) = (0, 0);
    while at < chars.len() {
        if chars.get(at) == Some(&'\n') {
            let mut end = at + 1;
            while chars.get(end).is_some_and(|c| is_js_space(*c)) {
                end += 1;
            }
            let last = (at + 1..end).rev().find(|&i| chars.get(i) == Some(&'\n'));
            if let Some(last) = last {
                out.push(chars.get(from..at).unwrap_or_default().iter().collect());
                from = last + 1;
                at = last + 1;
                continue;
            }
        }
        at += 1;
    }
    out.push(chars.get(from..).unwrap_or_default().iter().collect());
    out
}

/// The wording with its fields filled in. A field with no value is left blank, and a paragraph
/// left with nothing in it goes, so an empty optional field leaves no gap.
///
/// ```
/// use domain_institution::certificates::{Values, fill_certificate};
///
/// let mut values = Values::default();
/// values.set("name", "Asha");
/// assert_eq!(fill_certificate("Hello {{name}}.\n\n{{remarks}}\n\nBye", &values), "Hello Asha.\n\nBye");
/// ```
#[must_use]
pub fn fill_certificate(text: &str, values: &Values) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut filled = String::with_capacity(text.len());
    let mut at = 0;
    for hit in hits(&chars) {
        filled.extend(chars.get(at..hit.start).unwrap_or_default());
        if find(&hit.name).is_some() {
            filled.push_str(values.get(&hit.name).unwrap_or_default());
        }
        at = hit.end;
    }
    filled.extend(chars.get(at..).unwrap_or_default());
    paragraphs(&filled)
        .iter()
        .map(|p| p.trim_matches(is_js_space))
        .filter(|p| !p.is_empty())
        .collect::<Vec<_>>()
        .join("\n\n")
}

/// Whether text is a number prefix: one to eight capital letters or digits.
///
/// ```
/// use domain_institution::certificates::is_prefix;
///
/// assert!(is_prefix("TC") && is_prefix("A1B2C3D4"));
/// assert!(!is_prefix("tc") && !is_prefix("") && !is_prefix("ABCDEFGHI") && !is_prefix("TC\n"));
/// ```
#[must_use]
pub fn is_prefix(text: &str) -> bool {
    (1..=8).contains(&text.len())
        && text
            .bytes()
            .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit())
}

const MONTHS: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];

/// `27 October 2026`: a day written out, as it reads on paper whatever the date setting.
///
/// ```
/// use domain_institution::certificates::long_date;
///
/// assert_eq!(long_date("2026-10-27"), "27 October 2026");
/// assert_eq!(long_date("2026-10-07"), "7 October 2026");
/// assert_eq!(long_date("nonsense"), "");
/// ```
#[must_use]
pub fn long_date(iso_date: &str) -> String {
    let head = domain_core::text::cut_utf16(iso_date, 10);
    let mut parts = head
        .split('-')
        .map(|p| domain_core::text::js_number(p.trim_matches(is_js_space)));
    let (Some(Some(year)), Some(Some(month)), Some(Some(day))) =
        (parts.next(), parts.next(), parts.next())
    else {
        return String::new();
    };
    if year == 0.0 || month == 0.0 || day == 0.0 || !year.is_finite() || !month.is_finite() {
        return String::new();
    }
    #[allow(clippy::cast_possible_truncation)]
    let name = (month.fract() == 0.0)
        .then(|| usize::try_from(month as i64 - 1).ok())
        .flatten()
        .and_then(|i| MONTHS.get(i))
        .copied()
        .unwrap_or_default();
    format!("{day} {name} {year}")
}

/// A field's label in the middle of a sentence: `{IdNumber}` becomes `{idNumber}`, said in lower
/// case.
///
/// ```
/// use domain_institution::certificates::mid_sentence;
///
/// assert_eq!(mid_sentence("{IdNumber}"), "{idNumber}");
/// assert_eq!(mid_sentence("Full name"), "full name");
/// assert_eq!(mid_sentence(""), "");
/// ```
#[must_use]
pub fn mid_sentence(label: &str) -> String {
    let (brace, rest) = label
        .strip_prefix('{')
        .map_or(("", label), |rest| ("{", rest));
    let mut chars = rest.chars();
    match chars.next() {
        Some(first) if first != '\n' => {
            format!("{brace}{}{}", first.to_lowercase(), chars.as_str())
        }
        _ => label.to_owned(),
    }
}

/// What stops a certificate being issued: the fields its wording needs and the record lacks, said
/// as a sentence with the labels still in `{concept}` form.
///
/// ```
/// use domain_institution::certificates::missing_sentence;
///
/// assert_eq!(
///     missing_sentence(&["purpose"]),
///     "It cannot be issued without the purpose or reason. Add it first."
/// );
/// assert_eq!(
///     missing_sentence(&["idNumber", "dateOfBirth", "purpose"]),
///     "It cannot be issued without the {idNumber}, date of birth and purpose or reason. Add them first."
/// );
/// ```
#[must_use]
pub fn missing_sentence(missing: &[&str]) -> String {
    let labels: Vec<String> = missing
        .iter()
        .filter_map(|id| find(id))
        .map(|f| mid_sentence(f.label))
        .collect();
    let list = match labels.split_last() {
        Some((last, [])) => last.clone(),
        Some((last, rest)) => format!("{} and {last}", rest.join(", ")),
        None => String::new(),
    };
    format!(
        "It cannot be issued without the {list}. Add {} first.",
        if missing.len() == 1 { "it" } else { "them" }
    )
}
