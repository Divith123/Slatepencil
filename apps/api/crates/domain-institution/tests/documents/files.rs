//! A/B parity: the file and picture rules against `legacy/src/records/files/files.ts` and
//! `legacy/src/storage/*.ts`, run on seeded inputs (`parity/gen/institution-files.ts`).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)]

use domain_institution::files::{
    FileCheck, attachment_header, check_file, clean_file_name, node_base64, public_url_of,
    read_image_data_url, storage_key,
};
use serde_json::{Value, json};

fn text<'a>(i: &'a Value, name: &str) -> &'a str {
    i[name].as_str().unwrap()
}

fn bytes(hex_text: &str) -> Vec<u8> {
    (0..hex_text.len())
        .step_by(2)
        .map(|at| u8::from_str_radix(&hex_text[at..at + 2], 16).unwrap())
        .collect()
}

fn hex_of(data: &[u8]) -> String {
    data.iter()
        .map(|b| format!("{b:02x}"))
        .collect::<Vec<_>>()
        .concat()
}

#[test]
fn a_name_is_cleaned_like_the_legacy() {
    parity_kit::run(
        "files_clean_name",
        0.0,
        |i| json!({"name": clean_file_name(text(i, "name"))}),
    )
    .unwrap();
}

#[test]
fn a_file_is_kept_or_refused_in_the_same_words() {
    parity_kit::run("files_check", 0.0, |i| {
        match check_file(text(i, "name"), &bytes(text(i, "bytes"))) {
            FileCheck::Ok(content_type) => json!({"ok": content_type}),
            FileCheck::Refused(message) => json!({"err": message}),
        }
    })
    .unwrap();
}

#[test]
fn a_download_is_headed_like_the_legacy() {
    parity_kit::run(
        "files_header",
        0.0,
        |i| json!({"header": attachment_header(text(i, "name"))}),
    )
    .unwrap();
}

#[test]
fn a_storage_key_names_the_institution_and_the_record() {
    parity_kit::run("files_key", 0.0, |i| {
        let unique = "00000000-0000-4000-8000-000000000000";
        let key = storage_key(
            text(i, "workspace"),
            text(i, "type"),
            text(i, "target"),
            text(i, "name"),
            unique,
        );
        let head = format!(
            "workspaces/{}/records/{}/{}/",
            text(i, "workspace"),
            text(i, "type"),
            text(i, "target")
        );
        json!({
            "head": &key[..head.len()],
            "unique": key[head.len()..].starts_with(unique),
            "tail": &key[head.len() + 37..],
        })
    })
    .unwrap();
}

#[test]
fn a_public_address_is_made_like_the_legacy() {
    parity_kit::run(
        "files_public_url",
        0.0,
        |i| json!({"url": public_url_of(text(i, "endpoint"), text(i, "bucket"), text(i, "key"))}),
    )
    .unwrap();
}

#[test]
fn base64_is_read_as_node_reads_it() {
    parity_kit::run(
        "files_base64",
        0.0,
        |i| json!({"hex": hex_of(&node_base64(text(i, "text")))}),
    )
    .unwrap();
}

#[test]
fn an_image_is_taken_or_refused_in_the_same_words() {
    parity_kit::run("files_image", 0.0, |i| {
        match read_image_data_url(text(i, "dataUrl")) {
            Ok(image) => json!({"ok": {
                "contentType": image.content_type,
                "extension": image.extension,
                "bytes": hex_of(&image.bytes),
            }}),
            Err(message) => json!({"err": message}),
        }
    })
    .unwrap();
}
