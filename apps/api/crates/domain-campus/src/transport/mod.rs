//! Transport: how a vehicle, a route and its stops are read from what a request said, and the
//! trip a rider is marked on.

mod route;
mod stops;
#[cfg(test)]
mod tests;
mod vehicle;

pub use route::{RouteFields, read_route};
pub use stops::{StopPlan, plan_stops, read_time};
pub use vehicle::{VehicleFields, read_vehicle};

use serde_json::Value;

/// The two trips of a day.
pub const TRIP_DIRECTIONS: [&str; 2] = ["pickup", "drop"];

/// What a rider can be marked on a trip.
pub const RIDER_STATUSES: [&str; 3] = ["boarded", "alighted", "absent"];

/// The trip a request means: `drop` for a drop, anything else a pickup.
///
/// ```
/// use domain_campus::transport::direction;
/// use serde_json::json;
///
/// assert_eq!(direction(Some(&json!("drop"))), "drop");
/// assert_eq!(direction(Some(&json!("Drop"))), "pickup");
/// assert_eq!(direction(None), "pickup");
/// ```
#[must_use]
pub fn direction(value: Option<&Value>) -> &'static str {
    if value.and_then(Value::as_str) == Some("drop") {
        "drop"
    } else {
        "pickup"
    }
}

/// JavaScript's `Number(value)` for what a JSON body can hold: a number, text, a boolean or
/// `null`. An absent field is `NaN`, and so is a list or an object (a request never reaches these
/// rules with one: the form's checks refuse it first).
pub(crate) fn js_number_of(value: Option<&Value>) -> f64 {
    use domain_core::text::{is_js_space, js_number};

    match value {
        Some(Value::Number(n)) => n.as_f64().unwrap_or(f64::NAN),
        Some(Value::String(text)) => match text.trim_matches(is_js_space) {
            "Infinity" | "+Infinity" => f64::INFINITY,
            "-Infinity" => f64::NEG_INFINITY,
            trimmed => js_number(trimmed).unwrap_or(f64::NAN),
        },
        Some(Value::Bool(b)) => f64::from(u8::from(*b)),
        Some(Value::Null) => 0.0,
        Some(Value::Array(_) | Value::Object(_)) | None => f64::NAN,
    }
}

/// `Number.isInteger(n) && low <= n && n <= high`, as a whole number.
pub(crate) fn whole_within(n: f64, low: i64, high: i64) -> Option<i64> {
    #[allow(clippy::cast_precision_loss)] // the bounds are small
    let inside = n.is_finite() && n.fract() == 0.0 && n >= low as f64 && n <= high as f64;
    #[allow(clippy::cast_possible_truncation)] // inside the bounds just checked
    inside.then_some(n as i64)
}
