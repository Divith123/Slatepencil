//! How long names may be and how many places a section holds.

use domain_core::text::{is_js_space, js_number};
use serde_json::Value;

/// The longest a class's name may be.
pub const CLASS_NAME_MAX: usize = 40;
/// The longest a section's name may be.
pub const SECTION_NAME_MAX: usize = 20;
/// The most sections one class may have.
pub const SECTIONS_PER_CLASS_MAX: usize = 26;
/// The most places a section can hold.
pub const CAPACITY_MAX: u32 = 5000;

/// A section's limit: a whole number of places from 1 to [`CAPACITY_MAX`], or nothing for no limit
/// (`null` or an empty string). Text is read as JavaScript reads a number, so `" 7 "`, `"1e2"` and
/// `"0x10"` are 7, 100 and 16.
///
/// # Errors
///
/// `Err(())` for anything else; the caller says "Enter a whole number of places from 1 to 5000, or
/// leave it empty."
///
/// ```
/// use domain_academic::classes::read_capacity;
/// use serde_json::json;
///
/// assert_eq!(read_capacity(&json!(40)), Ok(Some(40)));
/// assert_eq!(read_capacity(&json!(" 7 ")), Ok(Some(7)));
/// assert_eq!(read_capacity(&json!(null)), Ok(None));
/// assert_eq!(read_capacity(&json!(0)), Err(()));
/// ```
#[allow(clippy::result_unit_err)] // the only failure is "not a valid capacity"
pub fn read_capacity(value: &Value) -> Result<Option<u32>, ()> {
    let number = match value {
        Value::Null => return Ok(None),
        Value::String(s) if s.is_empty() => return Ok(None),
        Value::String(s) => js_number(s.trim_matches(is_js_space)),
        Value::Number(n) => n.as_f64(),
        _ => None,
    };
    match number {
        Some(n) if n.fract() == 0.0 && n >= 1.0 && n <= f64::from(CAPACITY_MAX) => {
            #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // 1..=5000
            Ok(Some(n as u32))
        }
        _ => Err(()),
    }
}
