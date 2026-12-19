//! A/B parity: webhook signing, the address guard and API keys against
//! `legacy/src/integrations/**`. The address guard runs 600 seeds because it is the one rule here
//! whose failure is a security hole; every range edge is in the generator.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::too_many_lines
)]

use domain_operations::{
    integrations::api_keys::{bearer_of, hash_key, key_from_bytes},
    webhooks::{
        retry::retry_delay_minutes,
        secret_box::{open, seal_with_nonce},
        signing::{hint_of, sign, signature_header, verifies},
        ssrf::is_internal,
    },
};
use serde_json::{Value, json};

const EXACT: f64 = 0.0;

fn s<'a>(i: &'a Value, key: &str) -> &'a str {
    i[key].as_str().unwrap_or_default()
}

#[test]
fn signatures_are_byte_identical() {
    parity_kit::run("webhooks_sign", EXACT, |i| {
        json!(sign(
            s(i, "secret"),
            s(i, "id"),
            i["timestamp"].as_i64().unwrap(),
            s(i, "body")
        ))
    })
    .unwrap();
}

#[test]
fn rotation_headers_are_byte_identical() {
    parity_kit::run("webhooks_header", EXACT, |i| {
        let secrets: Vec<&str> = i["secrets"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(Value::as_str)
            .collect();
        json!(signature_header(
            &secrets,
            s(i, "id"),
            i["timestamp"].as_i64().unwrap(),
            s(i, "body")
        ))
    })
    .unwrap();
}

#[test]
fn verification_agrees_on_good_tampered_and_malformed_headers() {
    parity_kit::run("webhooks_verifies", EXACT, |i| {
        json!(verifies(
            s(i, "secret"),
            s(i, "header"),
            s(i, "id"),
            i["timestamp"].as_i64().unwrap(),
            s(i, "body")
        ))
    })
    .unwrap();
}

#[test]
fn hints_agree() {
    parity_kit::run("webhooks_hint", EXACT, |i| json!(hint_of(s(i, "secret")))).unwrap();
}

#[test]
fn the_address_guard_blocks_exactly_what_the_legacy_blocks() {
    parity_kit::run("ssrf_is_internal", EXACT, |i| {
        json!(is_internal(s(i, "address")))
    })
    .unwrap();
}

#[test]
fn key_hashes_agree() {
    parity_kit::run("api_keys_hash", EXACT, |i| json!(hash_key(s(i, "key")))).unwrap();
}

#[test]
fn bearer_headers_are_read_the_same() {
    parity_kit::run("api_keys_bearer", EXACT, |i| {
        json!(bearer_of(i["header"].as_str()))
    })
    .unwrap();
}

#[test]
fn a_made_key_has_the_legacy_shape() {
    parity_kit::run("api_keys_shape", EXACT, |_| {
        let made = key_from_bytes(&[9; 32]);
        json!({
            "prefixOk": made.key.starts_with("slp_") && made.prefix == made.key[..10],
            "hashOk": made.hash == hash_key(&made.key),
            "length": made.key.len(),
        })
    })
    .unwrap();
}

#[test]
fn what_the_legacy_sealed_is_opened_the_same() {
    parity_kit::run("webhook_secret_box", EXACT, |i| {
        match open(s(i, "sealed"), s(i, "server")) {
            Ok(plain) => json!({"ok": plain}),
            Err(_) => json!({"error": true}),
        }
    })
    .unwrap();
}

#[test]
fn a_secret_sealed_here_opens_and_a_changed_one_does_not() {
    let server = "a-server-secret-of-at-least-thirty-two-characters";
    for (n, plain) in ["whsec_abc", "", "ünï \u{1F600}", &"x".repeat(500)]
        .into_iter()
        .enumerate()
    {
        let nonce = [u8::try_from(n).unwrap(); 12];
        let sealed = seal_with_nonce(plain, server, &nonce).unwrap();
        assert_eq!(open(&sealed, server).unwrap(), plain);
        let mut parts: Vec<String> = sealed.split('.').map(str::to_owned).collect();
        parts[1] = "AAAAAAAAAAAAAAAAAAAAAA==".to_owned();
        assert!(
            open(&parts.join("."), server).is_err(),
            "a changed tag must not open"
        );
    }
}

#[test]
fn retries_wait_the_same_minutes() {
    parity_kit::run("webhook_retry_delay", EXACT, |i| {
        // A count of attempts is a whole, non-negative number. JavaScript indexed its table with
        // -1 or 1.5 too and got `undefined`, which is `None` here.
        let minutes = i["made"]
            .as_u64()
            .and_then(|made| u32::try_from(made).ok())
            .and_then(retry_delay_minutes);
        json!({"minutes": minutes})
    })
    .unwrap();
}
