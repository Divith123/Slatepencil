//! What a person typed into a marks cell, understood.

use domain_core::text::{escape_braces, is_js_space};
use serde_json::Value;

/// What a marks cell says.
#[derive(Debug, Clone, PartialEq)]
pub enum MarksInput {
    /// A number of marks.
    Marks(f64),
    /// The student did not sit the paper.
    Absent,
    /// Take the entry away.
    Clear,
    /// What is wrong with it, in words for the person who typed it.
    Error(String),
}

/// JavaScript's `String(number)` for a finite number: the shortest digits that read back the same,
/// in plain notation from `1e-6` up to (not including) `1e21`, in exponent notation outside it.
///
/// ```
/// use domain_academic::exams::js_number_text;
///
/// assert_eq!(js_number_text(85.0), "85");
/// assert_eq!(js_number_text(0.5), "0.5");
/// assert_eq!(js_number_text(1e-7), "1e-7");
/// assert_eq!(js_number_text(1e21), "1e+21");
/// assert_eq!(js_number_text(-0.0), "0");
/// ```
#[must_use]
pub fn js_number_text(value: f64) -> String {
    if value == 0.0 {
        return "0".to_owned();
    }
    let sign = if value < 0.0 { "-" } else { "" };
    let scientific = format!("{:e}", value.abs());
    let (mantissa, exponent) = scientific.split_once('e').unwrap_or((&scientific, "0"));
    let digits: String = mantissa.chars().filter(char::is_ascii_digit).collect();
    let point: i64 = exponent.parse::<i64>().unwrap_or(0) + 1;
    let count = i64::try_from(digits.len()).unwrap_or(0);
    let body = if (count..=21).contains(&point) {
        format!(
            "{digits}{}",
            "0".repeat(usize::try_from(point - count).unwrap_or(0))
        )
    } else if 0 < point && point <= 21 {
        let split = usize::try_from(point).unwrap_or(0);
        format!(
            "{}.{}",
            digits.get(..split).unwrap_or(""),
            digits.get(split..).unwrap_or("")
        )
    } else if -6 < point && point <= 0 {
        format!(
            "0.{}{digits}",
            "0".repeat(usize::try_from(-point).unwrap_or(0))
        )
    } else {
        let e = point - 1;
        let tail = digits.get(1..).unwrap_or("");
        let lead = digits.get(..1).unwrap_or("");
        let fraction = if tail.is_empty() {
            String::new()
        } else {
            format!(".{tail}")
        };
        format!(
            "{lead}{fraction}e{}{}",
            if e < 0 { "-" } else { "+" },
            e.abs()
        )
    };
    format!("{sign}{body}")
}

fn is_plain_number(text: &str) -> bool {
    let all_digits = |part: &str| !part.is_empty() && part.bytes().all(|b| b.is_ascii_digit());
    match text.split_once('.') {
        None => all_digits(text),
        Some((whole, fraction)) => all_digits(whole) && all_digits(fraction),
    }
}

fn at_most_two_places(text: &str) -> bool {
    text.split_once('.')
        .is_none_or(|(_, fraction)| fraction.len() <= 2)
}

/// Reads a marks cell: a number up to the paper's maximum, in whole or half or hundredths; "A" or
/// "absent" for a student who did not sit it; empty to take the entry away. Anything else says what
/// is wrong, in words for the person who typed it.
///
/// `raw` is what the request held: a number, text, or anything else (read as empty).
///
/// # Differs from the legacy
///
/// Text a person typed that holds a brace has the brace doubled in the message, so it is never read
/// as a `{concept}` placeholder.
///
/// ```
/// use domain_academic::exams::{MarksInput, parse_marks};
/// use serde_json::json;
///
/// assert_eq!(parse_marks(Some(&json!("12,5")), 20), MarksInput::Marks(12.5));
/// assert_eq!(parse_marks(Some(&json!(" Abs ")), 20), MarksInput::Absent);
/// assert_eq!(parse_marks(None, 20), MarksInput::Clear);
/// assert_eq!(
///     parse_marks(Some(&json!(21)), 20),
///     MarksInput::Error("21 is more than the 20 marks available.".into())
/// );
/// ```
#[must_use]
pub fn parse_marks(raw: Option<&Value>, max_marks: i64) -> MarksInput {
    let text = match raw {
        Some(Value::Number(n)) => n.as_f64().map_or_default(js_number_text),
        Some(Value::String(s)) => s.trim_matches(is_js_space).to_owned(),
        _ => String::new(),
    };
    if text.is_empty() {
        return MarksInput::Clear;
    }
    if matches!(text.to_lowercase().as_str(), "a" | "ab" | "abs" | "absent") {
        return MarksInput::Absent;
    }
    let normal = text.replacen(',', ".", 1);
    if !is_plain_number(&normal) {
        return MarksInput::Error(format!(
            "\"{}\" is not marks. Type a number, or A if they were absent.",
            escape_braces(&text)
        ));
    }
    if !at_most_two_places(&normal) {
        return MarksInput::Error("Marks can have at most two decimal places.".to_owned());
    }
    let value = normal.parse::<f64>().unwrap_or(f64::NAN);
    #[allow(clippy::cast_precision_loss)] // a paper carries at most 1000 marks
    if value > max_marks as f64 {
        return MarksInput::Error(format!(
            "{} is more than the {max_marks} marks available.",
            escape_braces(&text)
        ));
    }
    MarksInput::Marks(value)
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn a_cell_is_a_number_an_absence_nothing_or_a_reason() {
        let say = |v: Value| parse_marks(Some(&v), 100);
        assert_eq!(say(json!("")), MarksInput::Clear);
        assert_eq!(say(json!(null)), MarksInput::Clear);
        assert_eq!(say(json!(true)), MarksInput::Clear);
        assert_eq!(say(json!("ABSENT")), MarksInput::Absent);
        assert_eq!(say(json!("7.25")), MarksInput::Marks(7.25));
        assert_eq!(say(json!(100)), MarksInput::Marks(100.0));
        assert!(matches!(say(json!("1.234")), MarksInput::Error(m) if m.contains("two decimal")));
        assert!(matches!(say(json!("-3")), MarksInput::Error(m) if m.contains("is not marks")));
        assert!(matches!(say(json!("1,2,3")), MarksInput::Error(m) if m.contains("is not marks")));
        assert!(matches!(say(json!("{x}")), MarksInput::Error(m) if m.contains("{{x}}")));
    }

    #[test]
    fn numbers_are_written_as_javascript_writes_them() {
        for (value, text) in [
            (0.1, "0.1"),
            (123_456.789, "123456.789"),
            (1e20, "100000000000000000000"),
            (1.5e300, "1.5e+300"),
            (1.234e-8, "1.234e-8"),
            (0.000_001, "0.000001"),
            (-5.0, "-5"),
        ] {
            assert_eq!(js_number_text(value), text);
        }
    }
}
