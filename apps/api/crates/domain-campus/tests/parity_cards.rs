//! A/B parity: the card QR code against `packages/shared/src/cards/payload.ts` and
//! `legacy/src/cards/card-payload.ts`, with fixed test secrets. The signature must be
//! byte-identical, or a card printed by one API is rejected by the other.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::too_many_lines
)]

use domain_campus::cards::{Payload, code_of, is_signed, read_payload};
use serde_json::{Value, json};

fn s<'a>(i: &'a Value, key: &str) -> &'a str {
    i[key].as_str().unwrap_or_default()
}

#[test]
fn scanned_text_is_read_the_same() {
    parity_kit::run("cards_read_payload", 0.0, |i| {
        json!(
            read_payload(s(i, "text"))
                .map(|p| json!({"cardId": p.card_id, "signature": p.signature}))
        )
    })
    .unwrap();
}

#[test]
fn codes_are_byte_identical() {
    parity_kit::run("cards_code_of", 0.0, |i| {
        json!(code_of(s(i, "secret"), s(i, "workspaceId"), s(i, "cardId")))
    })
    .unwrap();
}

#[test]
fn signatures_are_judged_the_same() {
    parity_kit::run("cards_is_signed", 0.0, |i| {
        let payload = Payload {
            card_id: s(i, "cardId").to_owned(),
            signature: s(i, "signature").to_owned(),
        };
        json!(is_signed(s(i, "secret"), s(i, "workspaceId"), &payload))
    })
    .unwrap();
}

#[test]
fn the_library_starts_from_the_same_rules() {
    use domain_campus::library::default_rules;
    parity_kit::run("library_default_rules", 0.0, |i| {
        let rules = default_rules(
            i["type"].as_str().unwrap(),
            i["kind"].as_str().unwrap(),
            i["currency"].as_str().unwrap(),
        );
        serde_json::json!({
            "loanDays": rules.loan_days,
            "finePerDay": rules.fine_per_day,
            "maxLoans": rules.max_loans,
            "maxRenewals": rules.max_renewals,
        })
    })
    .unwrap();
}
