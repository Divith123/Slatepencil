//! Reading and validating a payment request, with the legacy API's messages.
//!
//! The wire body is parsed as loose JSON first so each field can say what is wrong with *it*
//! ("Enter the amount received."), the way the web form shows it, rather than a generic parse error.

use api_contract::ApiError;
use domain_core::{
    calendar::is_day,
    idempotency::{IdempotencyKey, payload_hash},
    text::clean_text,
};

use crate::http::is_uuid;
use serde_json::{Value, json};

/// The largest amount one payment may carry, in minor units.
pub(in crate::fees) const MAX_AMOUNT: i64 = 1_000_000_000_000;
/// How a payment can be made.
pub const METHODS: [&str; 6] = ["cash", "cheque", "bank-transfer", "card", "online", "other"];
const REFERENCE_MAX: usize = 80;
const NOTE_MAX: usize = 200;
const CHARGES_MAX: usize = 500;

/// A payment request that passed every rule that needs no database.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PaymentInput {
    /// The student paying.
    pub student_id: String,
    /// Minor units, 1 to 10^12.
    pub amount: i64,
    /// One of [`METHODS`].
    pub method: String,
    /// The day it was paid, `YYYY-MM-DD`, or `None` for today at the institution.
    pub paid_on: Option<String>,
    /// A cheque number or transaction id.
    pub reference: String,
    /// A free note.
    pub note: String,
    /// The charges to settle, or `None` for the oldest dues first.
    pub charge_ids: Option<Vec<String>>,
    /// The caller's key for this attempt.
    pub key: Option<IdempotencyKey>,
}

/// The legacy `parseIsoDate`: a real day in the years 2000 to 2100.
pub(in crate::fees) fn payment_day(text: &str) -> bool {
    is_day(text)
        && text
            .get(..4)
            .and_then(|y| y.parse::<u32>().ok())
            .is_some_and(|y| (2000..=2100).contains(&y))
}

fn text_field(
    body: &serde_json::Map<String, Value>,
    name: &str,
    max: usize,
) -> Result<String, ApiError> {
    match body.get(name) {
        None | Some(Value::Null) => Ok(String::new()),
        Some(Value::String(s)) => {
            if s.trim().chars().count() > max {
                return Err(ApiError::invalid(format!(
                    "Keep the {name} under {max} characters."
                )));
            }
            Ok(clean_text(s, max))
        }
        Some(_) => Err(ApiError::invalid(format!("The {name} must be text."))),
    }
}

impl PaymentInput {
    /// Validates a request body and the optional `Idempotency-Key` header. Fields the endpoint does not
    /// declare are ignored, as the legacy validation pipe ignored them.
    ///
    /// The key in the header wins over `clientRequestId` in the body; both name the same attempt.
    ///
    /// # Errors
    ///
    /// [`ApiError::Invalid`] with the message the form shows next to the field.
    pub fn parse(body: &Value, header_key: Option<&str>) -> Result<Self, ApiError> {
        let map = body
            .as_object()
            .ok_or_else(|| ApiError::invalid("Send the payment as a JSON object."))?;
        let student_id = map
            .get("studentId")
            .and_then(Value::as_str)
            .filter(|s| is_uuid(s))
            .ok_or_else(|| ApiError::invalid("Choose the {person}."))?
            .to_owned();
        let amount = map
            .get("amount")
            .and_then(Value::as_i64)
            .filter(|a| (1..=MAX_AMOUNT).contains(a))
            .ok_or_else(|| ApiError::invalid("Enter the amount received."))?;
        let method = map
            .get("method")
            .and_then(Value::as_str)
            .filter(|m| METHODS.contains(m))
            .ok_or_else(|| ApiError::invalid("Choose how it was paid."))?
            .to_owned();
        let paid_on = match map.get("paidOn") {
            None | Some(Value::Null) => None,
            Some(Value::String(s)) if payment_day(s) => Some(s.clone()),
            Some(_) => return Err(ApiError::invalid("Choose the date it was paid.")),
        };
        let charge_ids = match map.get("chargeIds") {
            None | Some(Value::Null) => None,
            Some(Value::Array(items)) => {
                let ids: Vec<String> = items
                    .iter()
                    .filter_map(Value::as_str)
                    .map(str::to_owned)
                    .collect();
                if items.len() > CHARGES_MAX
                    || ids.len() != items.len()
                    || ids.iter().any(|id| !is_uuid(id))
                {
                    return Err(ApiError::invalid("One of those charges was not found."));
                }
                if ids.is_empty() {
                    return Err(ApiError::invalid("Choose at least one charge."));
                }
                Some(ids)
            }
            Some(_) => return Err(ApiError::invalid("One of those charges was not found.")),
        };
        let body_key = match map.get("clientRequestId") {
            None | Some(Value::Null) => None,
            Some(Value::String(s)) if s.is_empty() => None,
            Some(Value::String(s)) => Some(s.as_str()),
            Some(_) => {
                return Err(ApiError::invalid(
                    "That request id is not in a usable form.",
                ));
            }
        };
        let key = header_key
            .or(body_key)
            .map(IdempotencyKey::parse)
            .transpose()
            .map_err(|e| ApiError::invalid(e.to_string()))?;
        Ok(Self {
            student_id,
            amount,
            method,
            paid_on,
            reference: text_field(map, "reference", REFERENCE_MAX)?,
            note: text_field(map, "note", NOTE_MAX)?,
            charge_ids,
            key,
        })
    }

    /// The fingerprint of what this request asks for, without the key that names the attempt.
    #[must_use]
    pub fn fingerprint(&self) -> String {
        let mut charges = self.charge_ids.clone();
        if let Some(c) = charges.as_mut() {
            c.sort();
            c.dedup();
        }
        payload_hash(&json!({
            "studentId": self.student_id,
            "amount": self.amount,
            "method": self.method,
            "paidOn": self.paid_on,
            "reference": self.reference,
            "note": self.note,
            "chargeIds": charges,
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const STUDENT: &str = "3f2c1a9e-0000-4000-8000-000000000001";

    fn ok() -> Value {
        json!({"studentId": STUDENT, "amount": 5000, "method": "cash"})
    }

    fn message(body: &Value) -> String {
        PaymentInput::parse(body, None).unwrap_err().to_string()
    }

    #[test]
    fn a_minimal_request_is_accepted_and_trimmed() {
        let mut body = ok();
        body["reference"] = json!("  CH \n 123  ");
        let input = PaymentInput::parse(&body, None).unwrap();
        assert_eq!((input.amount, input.reference.as_str()), (5000, "CH 123"));
        assert!(input.paid_on.is_none() && input.charge_ids.is_none() && input.key.is_none());
    }

    #[test]
    fn every_field_says_what_is_wrong_with_it() {
        let with = |k: &str, v: Value| {
            let mut b = ok();
            b[k] = v;
            b
        };
        assert_eq!(
            message(&with("studentId", json!("nope"))),
            "Choose the {person}."
        );
        assert_eq!(
            message(&with("amount", json!(0))),
            "Enter the amount received."
        );
        assert_eq!(
            message(&with("amount", json!(1.5))),
            "Enter the amount received."
        );
        assert_eq!(
            message(&with("amount", json!("500"))),
            "Enter the amount received."
        );
        assert_eq!(
            message(&with("amount", json!(MAX_AMOUNT + 1))),
            "Enter the amount received."
        );
        assert_eq!(
            message(&with("method", json!("barter"))),
            "Choose how it was paid."
        );
        assert_eq!(
            message(&with("paidOn", json!("2026-02-30"))),
            "Choose the date it was paid."
        );
        assert_eq!(
            message(&with("paidOn", json!("1999-12-31"))),
            "Choose the date it was paid."
        );
        assert_eq!(
            message(&with("chargeIds", json!(["x"]))),
            "One of those charges was not found."
        );
        assert_eq!(
            message(&with("chargeIds", json!([]))),
            "Choose at least one charge."
        );
        assert_eq!(
            message(&with("clientRequestId", json!("short"))),
            "That request id is not in a usable form."
        );
        assert_eq!(
            message(&with("reference", json!("x".repeat(81)))),
            "Keep the reference under 80 characters."
        );
        // A field the endpoint does not declare is dropped, as the legacy validation pipe dropped it.
        let mut extra = ok();
        extra["surprise"] = json!(1);
        assert!(PaymentInput::parse(&extra, None).is_ok());
        assert!(message(&json!([1])).contains("JSON object"));
    }

    #[test]
    fn the_header_key_wins_and_is_validated() {
        let mut body = ok();
        body["clientRequestId"] = json!("body-key-0001");
        assert_eq!(
            PaymentInput::parse(&body, Some("header-key-1"))
                .unwrap()
                .key
                .unwrap()
                .as_str(),
            "header-key-1"
        );
        assert_eq!(
            PaymentInput::parse(&body, None)
                .unwrap()
                .key
                .unwrap()
                .as_str(),
            "body-key-0001"
        );
        assert!(PaymentInput::parse(&ok(), Some("no")).is_err());
    }

    #[test]
    fn the_fingerprint_ignores_the_key_and_the_order_of_charges() {
        let a = "3f2c1a9e-0000-4000-8000-0000000000aa";
        let b = "3f2c1a9e-0000-4000-8000-0000000000bb";
        let mut one = ok();
        one["chargeIds"] = json!([a, b]);
        let mut two = ok();
        two["chargeIds"] = json!([b, a, a]);
        two["clientRequestId"] = json!("a-different-key");
        assert_eq!(
            PaymentInput::parse(&one, None).unwrap().fingerprint(),
            PaymentInput::parse(&two, None).unwrap().fingerprint()
        );
        let mut dearer = one.clone();
        dearer["amount"] = json!(5001);
        assert_ne!(
            PaymentInput::parse(&one, None).unwrap().fingerprint(),
            PaymentInput::parse(&dearer, None).unwrap().fingerprint()
        );
    }

    #[test]
    fn uuids_are_hyphenated_hex() {
        assert!(is_uuid(STUDENT) && is_uuid(&STUDENT.to_uppercase()));
        assert!(
            !is_uuid("3f2c1a9e00004000800000000000000001")
                && !is_uuid("3f2c1a9e-0000-4000-8000-00000000000g")
        );
    }
}
