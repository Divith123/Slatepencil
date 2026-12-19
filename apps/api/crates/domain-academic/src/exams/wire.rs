//! How a number the legacy computed in floating point goes onto the wire: as `JSON.stringify` wrote
//! it, so a whole value is `85` and not `85.0`.

use serde::Serializer;

/// Writes a whole number as an integer and anything else as a float.
///
/// # Errors
///
/// The serializer's own error.
#[allow(clippy::cast_possible_truncation)] // only values below 2^53 are written as integers
pub fn number<S: Serializer>(value: &f64, serializer: S) -> Result<S::Ok, S::Error> {
    if value.is_finite() && value.fract() == 0.0 && value.abs() < 9_007_199_254_740_992.0 {
        serializer.serialize_i64(*value as i64)
    } else {
        serializer.serialize_f64(*value)
    }
}

/// [`number`] for a value that may be missing (`null`).
///
/// # Errors
///
/// The serializer's own error.
pub fn optional_number<S: Serializer>(
    value: &Option<f64>,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    match value {
        Some(inner) => number(inner, serializer),
        None => serializer.serialize_none(),
    }
}

#[cfg(test)]
mod tests {
    use serde::Serialize;

    #[derive(Serialize)]
    struct Holder {
        #[serde(serialize_with = "super::number")]
        value: f64,
        #[serde(serialize_with = "super::optional_number")]
        maybe: Option<f64>,
    }

    #[test]
    fn whole_numbers_are_integers_and_the_rest_floats() {
        let text = |value, maybe| serde_json::to_string(&Holder { value, maybe }).unwrap();
        assert_eq!(text(85.0, None), r#"{"value":85,"maybe":null}"#);
        assert_eq!(text(85.5, Some(3.0)), r#"{"value":85.5,"maybe":3}"#);
        assert_eq!(text(-0.0, Some(0.1)), r#"{"value":0,"maybe":0.1}"#);
    }
}
