//! One value in a downloaded table.

use std::num::FpCategory;

use serde::{Serialize, Serializer};
use serde_json::Value;

/// Every whole number up to here is exactly a `f64`, and JavaScript writes it as its digits.
const EXACT_WHOLE: f64 = 9_007_199_254_740_992.0;

/// One value in a downloaded table: text, a number or nothing. Dates are `YYYY-MM-DD`; money is in
/// whole currency units.
#[derive(Debug, Clone, PartialEq)]
pub enum Cell {
    /// Text.
    Text(String),
    /// A whole number.
    Int(i64),
    /// A number with a fraction (money in whole units).
    Float(f64),
    /// Nothing.
    Null,
}

/// The whole number a float stands for, when JavaScript would write it without a fraction or an
/// exponent: `1500.0` is `1500`, `1500.5` is not whole, `-0.0` is `0`.
#[allow(clippy::cast_possible_truncation)] // checked to be whole and within 2^53 just above
fn whole(n: f64) -> Option<i64> {
    let is_whole = n.is_finite()
        && n.abs() <= EXACT_WHOLE
        && matches!((n - n.trunc()).classify(), FpCategory::Zero);
    is_whole.then_some(n as i64)
}

impl Serialize for Cell {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Text(text) => serializer.serialize_str(text),
            Self::Int(n) => serializer.serialize_i64(*n),
            Self::Float(n) => match whole(*n) {
                Some(n) => serializer.serialize_i64(n),
                None if n.is_finite() => serializer.serialize_f64(*n),
                // `JSON.stringify(NaN)` is `null`.
                None => serializer.serialize_none(),
            },
            Self::Null => serializer.serialize_none(),
        }
    }
}

impl From<Option<String>> for Cell {
    fn from(value: Option<String>) -> Self {
        value.map_or(Self::Null, Self::Text)
    }
}

impl From<String> for Cell {
    fn from(value: String) -> Self {
        Self::Text(value)
    }
}

impl From<Option<i32>> for Cell {
    fn from(value: Option<i32>) -> Self {
        value.map_or(Self::Null, |n| Self::Int(i64::from(n)))
    }
}

impl Cell {
    /// The cell as the import of its list reads it from a spreadsheet row: nothing is an empty
    /// cell, and a whole amount is the number `1500`, not `1500.0`, as in JavaScript.
    ///
    /// ```
    /// use domain_institution::exports::Cell;
    /// use serde_json::json;
    ///
    /// assert_eq!(Cell::Float(1500.0).as_import_cell().to_string(), "1500");
    /// assert_eq!(Cell::Float(1500.5).as_import_cell(), json!(1500.5));
    /// assert_eq!(Cell::Null.as_import_cell(), json!(""));
    /// ```
    #[must_use]
    pub fn as_import_cell(&self) -> Value {
        match self {
            Self::Text(text) => Value::String(text.clone()),
            Self::Int(n) => Value::from(*n),
            Self::Float(n) => match whole(*n) {
                Some(n) => Value::from(n),
                None => serde_json::Number::from_f64(*n).map_or(Value::Null, Value::Number),
            },
            Self::Null => Value::String(String::new()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn written(cell: &Cell) -> String {
        serde_json::to_string(cell).unwrap_or_default()
    }

    #[test]
    fn a_float_is_written_as_javascript_writes_it() {
        assert_eq!(written(&Cell::Float(1500.0)), "1500");
        assert_eq!(written(&Cell::Float(-0.0)), "0");
        assert_eq!(written(&Cell::Float(1500.5)), "1500.5");
        assert_eq!(written(&Cell::Float(0.1 + 0.2)), "0.30000000000000004");
        assert_eq!(
            written(&Cell::Float(9_000_000_000_000_000.0)),
            "9000000000000000"
        );
        assert_eq!(written(&Cell::Float(f64::NAN)), "null");
        assert_eq!(written(&Cell::Float(f64::INFINITY)), "null");
    }
}
