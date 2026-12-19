//! A route, as a request describes it.

use domain_core::text::{collapse_spaces, is_js_space};
use serde_json::{Map, Value};

use super::{js_number_of, whole_within};

/// A route as it is stored.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RouteFields {
    /// Spaces collapsed, at most 120 characters.
    pub name: String,
    /// Upper case, at most 12 characters.
    pub code: String,
    /// The vehicle that runs it, if one was chosen.
    pub vehicle_id: Option<String>,
    /// The monthly fee in minor units, 0 to 100 000 000; 0 when none was given.
    pub monthly_fee: i64,
    /// Whether it runs.
    pub active: bool,
}

/// Reads a route from an object whose fields may hold anything: a fee that is not a whole number
/// from 0 to 100 000 000 becomes 0, and an `active` that is not a boolean is `true`.
///
/// # Errors
///
/// The sentence for a name or code that is empty or too long.
///
/// ```
/// use domain_campus::transport::read_route;
/// use serde_json::json;
///
/// let ok = read_route(json!({"name": "North  Loop", "code": " n1 ", "monthlyFee": "2500", "vehicleId": ""}).as_object().unwrap()).unwrap();
/// assert_eq!((ok.name.as_str(), ok.code.as_str(), ok.monthly_fee, ok.vehicle_id), ("North Loop", "N1", 2500, None));
/// assert_eq!(read_route(json!({"name": "A"}).as_object().unwrap()), Err("Give the route a short code."));
/// ```
pub fn read_route(input: &Map<String, Value>) -> Result<RouteFields, &'static str> {
    let text = |key: &str| input.get(key).and_then(Value::as_str);
    let name = collapse_spaces(text("name").unwrap_or_default());
    if name.is_empty() {
        return Err("Give the route a name.");
    }
    if name.encode_utf16().count() > 120 {
        return Err("Keep the name under 120 characters.");
    }
    let code =
        text("code").map_or_else(String::new, |t| t.trim_matches(is_js_space).to_uppercase());
    if code.is_empty() {
        return Err("Give the route a short code.");
    }
    if code.encode_utf16().count() > 12 {
        return Err("Keep the code under 12 characters.");
    }
    Ok(RouteFields {
        name,
        code,
        vehicle_id: text("vehicleId")
            .filter(|id| !id.is_empty())
            .map(str::to_owned),
        monthly_fee: whole_within(js_number_of(input.get("monthlyFee")), 0, 100_000_000)
            .unwrap_or(0),
        active: input.get("active").and_then(Value::as_bool).unwrap_or(true),
    })
}
