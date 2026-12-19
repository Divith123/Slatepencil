//! A/B parity: the fields a certificate's wording uses and filling it in, its number, the code
//! and fingerprint anyone checks it with, the date as written, and the hash it is sealed with,
//! against `packages/shared/src/certificates` and `legacy/src/certificates` run on seeded inputs
//! (`parity/gen/certificates.ts`).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)]

use domain_institution::certificates::{
    CERTIFICATE_FIELDS, SealedContent, Values, certificate_number, fields_in, fill_certificate,
    fingerprint_of, format_code, is_prefix, long_date, missing_fields, read_code, seal_of,
    unknown_fields,
};
use serde_json::{Value, json};

fn values_of(raw: &Value) -> Values {
    let mut values = Values::default();
    for (name, value) in raw.as_object().unwrap() {
        if let Some(field) = CERTIFICATE_FIELDS.iter().find(|f| f.id == name) {
            values.set(field.id, value.as_str().unwrap());
        }
    }
    values
}

#[test]
fn the_fields_a_wording_names_are_found_like_the_legacy() {
    parity_kit::run("certificates_fields", 0.0, |i| {
        let text = i["text"].as_str().unwrap();
        json!({"fields": fields_in(text), "unknown": unknown_fields(text)})
    })
    .unwrap();
}

#[test]
fn the_fields_a_record_lacks_are_found_like_the_legacy() {
    parity_kit::run("certificates_missing", 0.0, |i| {
        let missing = missing_fields(i["text"].as_str().unwrap(), &values_of(&i["values"]));
        json!({"missing": missing})
    })
    .unwrap();
}

#[test]
fn a_wording_is_filled_in_like_the_legacy() {
    parity_kit::run("certificates_fill", 0.0, |i| {
        let filled = fill_certificate(i["text"].as_str().unwrap(), &values_of(&i["values"]));
        json!({"filled": filled})
    })
    .unwrap();
}

#[test]
fn a_prefix_is_accepted_like_the_legacy() {
    parity_kit::run(
        "certificates_prefix",
        0.0,
        |i| json!({"ok": is_prefix(i["text"].as_str().unwrap())}),
    )
    .unwrap();
}

#[test]
fn a_number_is_written_like_the_legacy() {
    parity_kit::run("certificates_number", 0.0, |i| {
        let number = certificate_number(
            i["prefix"].as_str().unwrap(),
            i32::try_from(i["year"].as_i64().unwrap()).unwrap(),
            i32::try_from(i["sequence"].as_i64().unwrap()).unwrap(),
        );
        json!({"number": number})
    })
    .unwrap();
}

#[test]
fn a_typed_code_is_read_like_the_legacy() {
    parity_kit::run(
        "certificates_read_code",
        0.0,
        |i| json!({"code": read_code(i["text"].as_str().unwrap())}),
    )
    .unwrap();
}

#[test]
fn a_code_is_grouped_like_the_legacy() {
    parity_kit::run(
        "certificates_format_code",
        0.0,
        |i| json!({"formatted": format_code(i["code"].as_str().unwrap())}),
    )
    .unwrap();
}

#[test]
fn a_fingerprint_is_cut_like_the_legacy() {
    parity_kit::run(
        "certificates_fingerprint",
        0.0,
        |i| json!({"fingerprint": fingerprint_of(i["hash"].as_str().unwrap())}),
    )
    .unwrap();
}

#[test]
fn a_date_is_written_out_like_the_legacy() {
    parity_kit::run(
        "certificates_long_date",
        0.0,
        |i| json!({"date": long_date(i["iso"].as_str().unwrap())}),
    )
    .unwrap();
}

#[test]
fn a_certificate_is_sealed_like_the_legacy() {
    parity_kit::run("certificates_seal", 0.0, |i| {
        let text = |name: &str| i[name].as_str().unwrap();
        let seal = seal_of(&SealedContent {
            workspace_id: text("workspaceId"),
            number: text("number"),
            kind: text("kind"),
            title: text("title"),
            body: text("body"),
            student_name: text("studentName"),
            issued_on: text("issuedOn"),
            signatory_name: text("signatoryName"),
            signatory_title: text("signatoryTitle"),
            template_version_id: text("templateVersionId"),
            verification_code: text("verificationCode"),
        });
        json!({"seal": seal})
    })
    .unwrap();
}
