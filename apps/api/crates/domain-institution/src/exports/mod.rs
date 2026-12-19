//! What a download of an institution's records is made of: the cells, the exact text the browser
//! and the server both fingerprint, and how the rows of a download are read back by an import.
//!
//! The rules are those of `packages/shared/src/data-records` and
//! `legacy/src/data-records/{snapshot,restore-checks.service}.ts`, held to them by
//! `tests/documents/exports.rs`.

mod cell;

use serde::Serialize;
use serde_json::{Map, Value};
use sha2::{Digest, Sha256};

pub use cell::Cell;

/// The most rows one download holds; a longer list is refused rather than cut short.
pub const MAX_EXPORT_ROWS: i64 = 50_000;

/// The exact text both sides fingerprint (`JSON.stringify({ columns, rows })`).
///
/// ```
/// use domain_institution::exports::{Cell, canonical_export};
///
/// let text = canonical_export(&["A".to_owned()], &[vec![Cell::Float(1500.0), Cell::Null, Cell::Text("x".into())]]);
/// assert_eq!(text, r#"{"columns":["A"],"rows":[[1500,null,"x"]]}"#);
/// ```
#[must_use]
pub fn canonical_export(columns: &[String], rows: &[Vec<Cell>]) -> String {
    #[derive(Serialize)]
    struct Canonical<'a> {
        columns: &'a [String],
        rows: &'a [Vec<Cell>],
    }
    serde_json::to_string(&Canonical { columns, rows }).unwrap_or_default()
}

/// The fingerprint a download carries: SHA-256 in hex of [`canonical_export`].
///
/// ```
/// use domain_institution::exports::checksum;
///
/// assert_eq!(
///     checksum(&[], &[]),
///     "5021a18642f0f17c1bfce9b758550e34b4cc89b286b179e6dd71a5a4d6194c95"
/// );
/// ```
#[must_use]
pub fn checksum(columns: &[String], rows: &[Vec<Cell>]) -> String {
    hex::encode(Sha256::digest(canonical_export(columns, rows).as_bytes()))
}

/// `toLocaleString("en-US")` of a whole number: thousands grouped by commas.
///
/// ```
/// use domain_institution::exports::with_commas;
///
/// assert_eq!(with_commas(50_000), "50,000");
/// assert_eq!(with_commas(1_234_567), "1,234,567");
/// assert_eq!(with_commas(-999), "-999");
/// ```
#[must_use]
pub fn with_commas(n: i64) -> String {
    let digits = n.unsigned_abs().to_string();
    let mut out = String::new();
    for (at, c) in digits.chars().enumerate() {
        if at > 0 && (digits.len() - at).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    if n < 0 { format!("-{out}") } else { out }
}

/// What a person is told when a list is longer than a download holds.
///
/// ```
/// use domain_institution::exports::list_too_long;
///
/// assert_eq!(
///     list_too_long(60_001),
///     "This list has 60,001 rows. A download holds at most 50,000."
/// );
/// ```
#[must_use]
pub fn list_too_long(total: i64) -> String {
    format!(
        "This list has {} rows. A download holds at most {}.",
        with_commas(total),
        with_commas(MAX_EXPORT_ROWS)
    )
}

/// One row of a download as its import reads it: each column under the field it fills, and the
/// line it has in the file. A column that fills no field (`None`) is left out.
///
/// ```
/// use domain_institution::exports::{Cell, import_row_of};
/// use serde_json::json;
///
/// let row = import_row_of(&[Some("name"), None, Some("amount")], &[Cell::Text("Tuition".into()), Cell::Null, Cell::Float(1500.0)], 2);
/// assert_eq!(row, json!({"line": 2, "name": "Tuition", "amount": 1500}));
/// ```
#[must_use]
pub fn import_row_of(keys: &[Option<&str>], cells: &[Cell], line: usize) -> Value {
    let mut row = Map::new();
    row.insert("line".to_owned(), Value::from(line));
    for (at, key) in keys.iter().enumerate() {
        if let Some(key) = key {
            row.insert(
                (*key).to_owned(),
                cells
                    .get(at)
                    .map_or_else(|| Value::String(String::new()), Cell::as_import_cell),
            );
        }
    }
    Value::Object(row)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_same_table_has_the_same_fingerprint_and_a_changed_one_does_not() {
        let columns = ["A".to_owned()];
        let one = vec![vec![Cell::Text("x".into())]];
        let two = vec![vec![Cell::Text("y".into())]];
        assert_eq!(checksum(&columns, &one), checksum(&columns, &one));
        assert_ne!(checksum(&columns, &one), checksum(&columns, &two));
        assert_ne!(
            checksum(&columns, &[vec![Cell::Text("007".into())]]),
            checksum(&columns, &[vec![Cell::Int(7)]])
        );
    }
}
