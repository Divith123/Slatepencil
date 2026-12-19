//! Structural comparison of two JSON values with a numeric tolerance.

use serde_json::Value;

/// Where two values first differ.
#[derive(Debug, Clone, PartialEq, thiserror::Error)]
#[error("{path}: expected {expected}, got {actual}")]
pub struct Mismatch {
    /// JSON path of the difference, e.g. `$.lines[2].amount`.
    pub path: String,
    /// What the legacy TypeScript produced.
    pub expected: String,
    /// What the Rust code produced.
    pub actual: String,
}

/// Compares `actual` (Rust) with `expected` (TypeScript).
///
/// Returns the largest absolute numeric difference seen (`0.0` when every number is identical).
///
/// # Errors
///
/// Returns the first [`Mismatch`]: a different type, key set, array length or string, or a number
/// whose absolute difference exceeds `epsilon`.
///
/// ```
/// use parity_kit::compare;
/// use serde_json::json;
///
/// let worst = compare(&json!(1.0000001), &json!(1.0), 1e-3).unwrap();
/// assert!(worst > 0.0 && worst < 1e-3);
/// assert!(compare(&json!(2), &json!(1), 0.5).is_err());
/// ```
pub fn compare(actual: &Value, expected: &Value, epsilon: f64) -> Result<f64, Mismatch> {
    let mut worst = 0.0_f64;
    walk(actual, expected, epsilon, "$", &mut worst)?;
    Ok(worst)
}

fn mismatch(path: &str, expected: &Value, actual: &Value) -> Mismatch {
    Mismatch {
        path: path.to_owned(),
        expected: expected.to_string(),
        actual: actual.to_string(),
    }
}

fn walk(a: &Value, e: &Value, eps: f64, path: &str, worst: &mut f64) -> Result<(), Mismatch> {
    match (a, e) {
        (Value::Number(x), Value::Number(y)) => number(x, y, eps, path, worst, a, e),
        (Value::Array(x), Value::Array(y)) => {
            if x.len() != y.len() {
                return Err(mismatch(
                    &format!("{path}.length"),
                    &Value::from(y.len()),
                    &Value::from(x.len()),
                ));
            }
            for (i, (xa, ye)) in x.iter().zip(y).enumerate() {
                walk(xa, ye, eps, &format!("{path}[{i}]"), worst)?;
            }
            Ok(())
        }
        (Value::Object(x), Value::Object(y)) => {
            for key in y.keys().chain(x.keys().filter(|k| !y.contains_key(*k))) {
                let child = format!("{path}.{key}");
                match (x.get(key), y.get(key)) {
                    (Some(xa), Some(ye)) => walk(xa, ye, eps, &child, worst)?,
                    (None, Some(ye)) => {
                        return Err(mismatch(&child, ye, &Value::String("<missing>".into())));
                    }
                    (Some(xa), None) => {
                        return Err(mismatch(&child, &Value::String("<missing>".into()), xa));
                    }
                    (None, None) => {}
                }
            }
            Ok(())
        }
        _ if a == e => Ok(()),
        _ => Err(mismatch(path, e, a)),
    }
}

fn number(
    x: &serde_json::Number,
    y: &serde_json::Number,
    eps: f64,
    path: &str,
    worst: &mut f64,
    a: &Value,
    e: &Value,
) -> Result<(), Mismatch> {
    if x == y {
        return Ok(());
    }
    if let (Some(i), Some(j)) = (x.as_i64(), y.as_i64()) {
        // Integers (money in minor units, counts, ordinals) are never "close": they are equal or wrong.
        return if i == j {
            Ok(())
        } else {
            Err(mismatch(path, e, a))
        };
    }
    match (x.as_f64(), y.as_f64()) {
        (Some(fx), Some(fy)) => {
            let diff = (fx - fy).abs();
            if diff <= eps {
                *worst = worst.max(diff);
                Ok(())
            } else {
                Err(mismatch(path, e, a))
            }
        }
        _ => Err(mismatch(path, e, a)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn path_of(actual: &Value, expected: &Value) -> String {
        compare(actual, expected, 0.0).unwrap_err().path
    }

    #[test]
    fn equal_values_report_no_error() {
        let v = json!({"a": [1, 2.5, "x", null, true], "b": {"c": []}});
        assert_eq!(compare(&v, &v, 0.0), Ok(0.0));
    }

    #[test]
    fn integers_are_never_close() {
        assert_eq!(path_of(&json!(2), &json!(1)), "$");
        assert!(
            compare(&json!(2), &json!(1), 10.0).is_err(),
            "an epsilon never excuses a wrong integer"
        );
    }

    #[test]
    fn floats_may_differ_by_the_epsilon_and_the_worst_difference_is_reported() {
        assert_eq!(
            compare(&json!([1.0, 2.0]), &json!([1.000_000_1, 2.000_000_3]), 1e-6)
                .map(|w| w > 2e-7 && w < 4e-7),
            Ok(true)
        );
        assert!(compare(&json!(1.0), &json!(1.1), 0.05).is_err());
        assert!(compare(&json!(1.5), &json!(1.5), 0.0).is_ok());
    }

    #[test]
    fn the_first_difference_is_located_by_its_path() {
        assert_eq!(
            path_of(&json!({"a": [1, 2, 3]}), &json!({"a": [1, 2, 4]})),
            "$.a[2]"
        );
        assert_eq!(path_of(&json!([1, 2]), &json!([1, 2, 3])), "$.length");
        assert_eq!(path_of(&json!({"a": 1}), &json!({"a": 1, "b": 2})), "$.b");
        assert_eq!(path_of(&json!({"a": 1, "b": 2}), &json!({"a": 1})), "$.b");
        assert_eq!(path_of(&json!("x"), &json!(1)), "$");
        assert_eq!(path_of(&json!(null), &json!(false)), "$");
    }

    #[test]
    fn a_mismatch_reads_in_words() {
        let m = compare(&json!(1), &json!(2), 0.0).unwrap_err();
        assert_eq!(m.to_string(), "$: expected 2, got 1");
    }
}
