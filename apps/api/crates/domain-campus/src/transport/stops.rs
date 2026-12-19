//! A route's stops: a whole list at a time.

use std::{collections::HashSet, hash::BuildHasher};

use domain_core::{
    calendar::is_clock,
    text::{collapse_spaces, cut_utf16, is_js_space},
};
use serde_json::Value;

/// One stop of the new list, and where it is written.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StopPlan {
    /// The stop of this route it changes in place, or none for a new one.
    pub id: Option<String>,
    /// At most 80 UTF-16 units; `Stop N` when none was given.
    pub name: String,
    /// Its place in the list, from 0.
    pub position: i32,
    /// When the bus is expected there in the morning, `HH:MM`.
    pub pickup_time: Option<String>,
    /// When the bus is expected there in the afternoon, `HH:MM`.
    pub drop_time: Option<String>,
}

/// A time as the bus is expected: `07:30`, or nothing.
///
/// ```
/// use domain_campus::transport::read_time;
/// use serde_json::json;
///
/// assert_eq!(read_time(Some(&json!(" 07:30 "))).as_deref(), Some("07:30"));
/// assert_eq!(read_time(Some(&json!("7:30"))), None);
/// assert_eq!(read_time(Some(&json!(730))), None);
/// ```
#[must_use]
pub fn read_time(value: Option<&Value>) -> Option<String> {
    let text = value?.as_str()?.trim_matches(is_js_space);
    is_clock(text).then(|| text.to_owned())
}

/// Plans the stops a list of stops asks for. Stops come as a whole list: whatever is not in the new
/// list is gone. A stop the list names by an id this route already has (`have`) is changed in
/// place, so the riders seated at it keep their stop; any other id is ignored and the stop is new.
/// At most 40 are read.
///
/// ```
/// use std::{collections::HashSet, hash::BuildHasher};
/// use domain_campus::transport::plan_stops;
/// use serde_json::json;
///
/// let have: HashSet<String> = ["s1".to_owned()].into();
/// let plan = plan_stops(Some(&json!([{"id": "s1", "name": " Gate  "}, {"id": "zz"}, {}])), &have);
/// assert_eq!(plan[0].id.as_deref(), Some("s1"));
/// assert_eq!(plan[0].name, "Gate");
/// assert_eq!((plan[1].id.clone(), plan[1].name.as_str()), (None, "Stop 2"));
/// assert_eq!(plan[2].position, 2);
/// ```
#[must_use]
pub fn plan_stops<S: BuildHasher>(
    asked: Option<&Value>,
    have: &HashSet<String, S>,
) -> Vec<StopPlan> {
    let Some(Value::Array(list)) = asked else {
        return Vec::new();
    };
    list.iter()
        .take(40)
        .enumerate()
        .map(|(index, one)| {
            let field = |key: &str| one.get(key);
            let name = cut_utf16(
                &collapse_spaces(field("name").and_then(Value::as_str).unwrap_or_default()),
                80,
            );
            StopPlan {
                id: field("id")
                    .and_then(Value::as_str)
                    .filter(|id| have.contains(*id))
                    .map(str::to_owned),
                name: if name.is_empty() {
                    format!("Stop {}", index + 1)
                } else {
                    name
                },
                position: i32::try_from(index).unwrap_or(i32::MAX),
                pickup_time: read_time(field("pickupTime")),
                drop_time: read_time(field("dropTime")),
            }
        })
        .collect()
}
