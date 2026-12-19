//! A/B parity: what a download is made of against the legacy `canonicalExport`, `sha256Hex`,
//! `importRowOf` and `readSnapshot`, run on seeded inputs (`parity/gen/data-records.ts`).

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::panic
)]

use domain_institution::exports::{
    Cell, MAX_EXPORT_ROWS, canonical_export, checksum, import_row_of, list_too_long,
};
use serde_json::{Value, json};

fn cell(value: &Value) -> Cell {
    match value {
        Value::Null => Cell::Null,
        Value::String(text) => Cell::Text(text.clone()),
        Value::Number(n) => n
            .as_i64()
            .map_or_else(|| Cell::Float(n.as_f64().unwrap()), Cell::Int),
        other => panic!("not a cell: {other}"),
    }
}

fn cells(value: &Value) -> Vec<Cell> {
    value.as_array().unwrap().iter().map(cell).collect()
}

#[test]
fn the_fingerprinted_text_and_its_checksum_are_the_legacy_ones() {
    parity_kit::run("data_records_canonical", 0.0, |i| {
        let columns: Vec<String> = i["columns"]
            .as_array()
            .unwrap()
            .iter()
            .map(|c| c.as_str().unwrap().to_owned())
            .collect();
        let rows: Vec<Vec<Cell>> = i["rows"].as_array().unwrap().iter().map(cells).collect();
        json!({
            "text": canonical_export(&columns, &rows),
            "checksum": checksum(&columns, &rows),
        })
    })
    .unwrap();
}

#[test]
fn a_row_of_a_download_is_read_by_its_import_like_the_legacy() {
    parity_kit::run("data_records_import_row", 0.0, |i| {
        let keys: Vec<Option<&str>> = i["keys"]
            .as_array()
            .unwrap()
            .iter()
            .map(Value::as_str)
            .collect();
        let line = usize::try_from(i["line"].as_u64().unwrap()).unwrap();
        json!({"row": import_row_of(&keys, &cells(&i["cells"]), line)})
    })
    .unwrap();
}

#[test]
fn a_list_that_is_too_long_is_refused_in_the_legacy_words() {
    parity_kit::run("data_records_too_long", 0.0, |i| {
        let total = i["total"].as_i64().unwrap();
        assert!(total > MAX_EXPORT_ROWS);
        json!({"err": list_too_long(total)})
    })
    .unwrap();
}
