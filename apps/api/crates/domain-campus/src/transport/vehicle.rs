//! A vehicle of the fleet, as a request describes it.

use domain_core::text::{collapse_spaces, cut_utf16, is_js_space};
use serde_json::{Map, Value};

use super::{js_number_of, whole_within};

/// A vehicle as it is stored.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VehicleFields {
    /// Spaces collapsed, at most 80 characters.
    pub name: String,
    /// Upper case, at most 20 characters.
    pub registration_number: String,
    /// Seats, 1 to 999; 30 when none were given.
    pub capacity: i64,
    /// The driver, at most 80 UTF-16 units.
    pub driver_name: String,
    /// The driver's phone, at most 40.
    pub driver_phone: String,
    /// A second adult on board, at most 80.
    pub attendant_name: String,
    /// Whether it carries wheelchairs.
    pub accessible: bool,
    /// Whether it can be put on a route.
    pub active: bool,
}

fn text<'a>(input: &'a Map<String, Value>, key: &str) -> Option<&'a str> {
    input.get(key).and_then(Value::as_str)
}

fn short(input: &Map<String, Value>, key: &str, max: usize) -> String {
    text(input, key).map_or_else(String::new, |t| cut_utf16(t.trim_matches(is_js_space), max))
}

/// Reads a vehicle from an object whose fields may hold anything: text is trimmed and cut, a
/// capacity that is not a whole number from 1 to 999 becomes 30, and a flag that is not a boolean
/// is `false` for `accessible` and `true` for `active`.
///
/// # Differs from the legacy
///
/// `slice` could cut a surrogate pair in half and leave a lone surrogate, which the database
/// refuses (a 500). Here a character that would not fit whole is dropped.
///
/// # Errors
///
/// The sentence for a name or registration number that is empty or too long.
///
/// ```
/// use domain_campus::transport::read_vehicle;
/// use serde_json::json;
///
/// let ok = read_vehicle(json!({"name": " Bus  1 ", "registrationNumber": " ka-01 "}).as_object().unwrap()).unwrap();
/// assert_eq!((ok.name.as_str(), ok.registration_number.as_str(), ok.capacity), ("Bus 1", "KA-01", 30));
/// let bad = read_vehicle(json!({"name": " "}).as_object().unwrap());
/// assert_eq!(bad, Err("Give the vehicle a name."));
/// ```
pub fn read_vehicle(input: &Map<String, Value>) -> Result<VehicleFields, &'static str> {
    let name = collapse_spaces(text(input, "name").unwrap_or_default());
    if name.is_empty() {
        return Err("Give the vehicle a name.");
    }
    if name.encode_utf16().count() > 80 {
        return Err("Keep the name under 80 characters.");
    }
    let registration_number = text(input, "registrationNumber")
        .map_or_else(String::new, |t| t.trim_matches(is_js_space).to_uppercase());
    if registration_number.is_empty() {
        return Err("Give the registration number.");
    }
    if registration_number.encode_utf16().count() > 20 {
        return Err("Keep the registration under 20 characters.");
    }
    Ok(VehicleFields {
        name,
        registration_number,
        capacity: whole_within(js_number_of(input.get("capacity")), 1, 999).unwrap_or(30),
        driver_name: short(input, "driverName", 80),
        driver_phone: short(input, "driverPhone", 40),
        attendant_name: short(input, "attendantName", 80),
        accessible: input.get("accessible") == Some(&Value::Bool(true)),
        active: input.get("active").and_then(Value::as_bool).unwrap_or(true),
    })
}
