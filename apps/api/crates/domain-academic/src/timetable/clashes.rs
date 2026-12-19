//! Rooms booked for two lessons at once.

use std::collections::HashMap;

use super::day_index;

/// One lesson that uses a room.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RoomUse {
    /// The weekday id.
    pub day: String,
    /// The period.
    pub period_id: String,
    /// The period's name.
    pub period_name: String,
    /// The room, as typed.
    pub room: String,
    /// The group that has the lesson there: `Class 5 · A`.
    pub place: String,
}

/// A room with more than one lesson in it in a period of a weekday.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RoomClash {
    /// The weekday id.
    pub day: String,
    /// The period.
    pub period_id: String,
    /// The period's name.
    pub period_name: String,
    /// The room, spelled as its first lesson spelled it.
    pub room: String,
    /// Every group that has a lesson in the room then, in the order the uses were given.
    pub places: Vec<String>,
}

/// The rooms used by more than one lesson at once, weekday by weekday. Rooms are the same when
/// their names are the same ignoring case. `uses` come in the order the day runs; within a
/// weekday the clashes keep the order in which their first lesson was met.
///
/// ```
/// use domain_academic::timetable::{RoomUse, room_clashes};
///
/// let used = |day: &str, room: &str, place: &str| RoomUse {
///     day: day.into(), period_id: "p1".into(), period_name: "Period 1".into(), room: room.into(), place: place.into(),
/// };
/// let clashes = room_clashes(&[used("tue", "Lab", "Class 5 · A"), used("mon", "Hall", "Class 6"), used("tue", "LAB", "Class 5 · B")]);
/// assert_eq!(clashes.len(), 1);
/// assert_eq!(clashes[0].places, ["Class 5 · A", "Class 5 · B"]);
/// ```
#[must_use]
pub fn room_clashes(uses: &[RoomUse]) -> Vec<RoomClash> {
    let mut found: Vec<RoomClash> = Vec::new();
    let mut at: HashMap<String, usize> = HashMap::new();
    for used in uses {
        let key = format!(
            "{}:{}:{}",
            used.day,
            used.period_id,
            used.room.to_lowercase()
        );
        let index = *at.entry(key).or_insert_with(|| {
            found.push(RoomClash {
                day: used.day.clone(),
                period_id: used.period_id.clone(),
                period_name: used.period_name.clone(),
                room: used.room.clone(),
                places: Vec::new(),
            });
            found.len() - 1
        });
        if let Some(clash) = found.get_mut(index) {
            clash.places.push(used.place.clone());
        }
    }
    found.retain(|clash| clash.places.len() > 1);
    found.sort_by_key(|clash| day_index(&clash.day));
    found
}
