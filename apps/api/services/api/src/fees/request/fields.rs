//! The values a fee request carries, once the body has passed its DTO. Each reader returns the clean
//! value or the sentence that says what to enter, as `fee-fields.ts` did.

use api_contract::ApiError;
use domain_core::text::clean_text;
use serde_json::Value;

use crate::fees::request::input::{MAX_AMOUNT, payment_day};

const NAME_MAX: usize = 80;
/// The longest note on a concession.
pub(in crate::fees) const NOTE_MAX: usize = 200;

/// What `cleanText` made of a value: text and numbers become text, anything else nothing.
pub(in crate::fees) fn loose_text(value: Option<&Value>, max: usize) -> String {
    match value {
        Some(Value::String(text)) => clean_text(text, max),
        Some(Value::Number(number)) => clean_text(&number.to_string(), max),
        _ => String::new(),
    }
}

/// The name of a fee or charge, or the sentence that says what to enter. `what` completes it.
pub(in crate::fees) fn read_name(value: Option<&Value>, what: &str) -> Result<String, ApiError> {
    let name = loose_text(value, NAME_MAX);
    if name.is_empty() {
        return Err(ApiError::invalid(format!("Give the {what} a name.")));
    }
    Ok(name)
}

/// A whole number of minor units above zero and within what one charge may carry.
pub(in crate::fees) fn parse_amount(value: Option<&Value>) -> Option<i64> {
    value
        .and_then(Value::as_i64)
        .filter(|amount| (1..=MAX_AMOUNT).contains(amount))
}

/// Like [`parse_amount`], but zero is allowed: a charge may carry no discount.
pub(in crate::fees) fn parse_discount(value: Option<&Value>) -> Option<i64> {
    match value.and_then(Value::as_i64) {
        Some(0) => Some(0),
        _ => parse_amount(value),
    }
}

/// An amount in minor units above zero.
pub(in crate::fees) fn read_amount(value: Option<&Value>) -> Result<i64, ApiError> {
    parse_amount(value).ok_or_else(|| ApiError::invalid("Enter an amount above zero."))
}

/// The date something falls due: a real day in the years 2000 to 2100.
pub(in crate::fees) fn read_due_date(value: Option<&Value>) -> Result<String, ApiError> {
    value
        .and_then(Value::as_str)
        .filter(|text| payment_day(text))
        .map(str::to_owned)
        .ok_or_else(|| ApiError::invalid("Choose the date it falls due."))
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn names_are_cleaned_and_amounts_and_days_are_judged_like_the_legacy() {
        assert_eq!(
            read_name(Some(&json!("  Bus \n fee ")), "fee").unwrap(),
            "Bus fee"
        );
        assert_eq!(
            read_name(Some(&json!(null)), "charge")
                .unwrap_err()
                .to_string(),
            "Give the charge a name."
        );
        assert_eq!(read_name(Some(&json!(7)), "fee").unwrap(), "7");
        assert_eq!(read_amount(Some(&json!(150_000))).unwrap(), 150_000);
        for bad in [
            json!(0),
            json!(-1),
            json!(MAX_AMOUNT + 1),
            json!(1.5),
            json!("5"),
        ] {
            assert!(read_amount(Some(&bad)).is_err(), "{bad}");
        }
        assert_eq!(parse_discount(Some(&json!(0))), Some(0));
        assert_eq!(parse_discount(Some(&json!(null))), None);
        assert!(read_due_date(Some(&json!("2026-02-29"))).is_err());
        assert!(read_due_date(Some(&json!("1999-01-01"))).is_err());
        assert_eq!(
            read_due_date(Some(&json!("2026-02-28"))).unwrap(),
            "2026-02-28"
        );
    }
}
