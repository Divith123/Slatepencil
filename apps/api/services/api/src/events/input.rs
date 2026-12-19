//! Reading the body of a request about an event or a club, and saying why one is refused.

use api_contract::ApiError;
use domain_institution::events::{
    CLUB_NAME_MAX, DESCRIPTION_MAX, EventError, EventFields, MEETS_MAX, Refusal, TITLE_MAX,
    VENUE_MAX, check_capacity, check_club_name, check_event, check_meets,
};
use serde_json::Value;

use crate::{
    error::AppError,
    http::{Checked, Field, Rule, check},
};

/// What a body said about one field: leave it, clear it, or give it this.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Change<T> {
    Keep,
    Clear,
    Set(T),
}

impl<T> Change<T> {
    /// The field's value after this change, given what it was.
    fn onto(self, was: T, cleared: T) -> T {
        match self {
            Self::Keep => was,
            Self::Clear => cleared,
            Self::Set(value) => value,
        }
    }
}

/// What an event request changes.
#[derive(Debug)]
pub(super) struct Patch {
    title: Change<String>,
    kind: Change<String>,
    description: Change<String>,
    venue: Change<String>,
    audience: Change<String>,
    starts_on: Change<String>,
    ends_on: Change<String>,
    start_time: Change<String>,
    end_time: Change<String>,
    closes_on: Change<String>,
    capacity: Change<i64>,
    /// The club that runs it: kept, cleared or set (its id is judged against the club table).
    pub(super) club_id: Change<String>,
}

const RULES: [(&str, Rule); 12] = [
    ("title", Rule::Text(TITLE_MAX * 4)),
    ("kind", Rule::Text(20)),
    ("description", Rule::Text(DESCRIPTION_MAX * 4)),
    ("venue", Rule::Text(VENUE_MAX * 4)),
    ("audience", Rule::Text(20)),
    ("startsOn", Rule::Text(40)),
    ("endsOn", Rule::Text(40)),
    ("startTime", Rule::Text(20)),
    ("endTime", Rule::Text(20)),
    ("closesOn", Rule::Text(40)),
    ("capacity", Rule::Whole),
    ("clubId", Rule::Text(64)),
];

fn text(kept: &Checked, name: &str) -> Change<String> {
    match kept.field(name) {
        Field::Missing => Change::Keep,
        Field::Set(Value::String(s)) => Change::Set(s.clone()),
        Field::Null | Field::Set(_) => Change::Clear,
    }
}

impl Patch {
    /// Reads the body of a create or an update.
    ///
    /// # Errors
    ///
    /// The first field that is not the kind of value it should be.
    pub(super) fn read(body: &Value) -> Result<Self, ApiError> {
        let kept = check(body, &RULES)?;
        Ok(Self {
            title: text(&kept, "title"),
            kind: text(&kept, "kind"),
            description: text(&kept, "description"),
            venue: text(&kept, "venue"),
            audience: text(&kept, "audience"),
            starts_on: text(&kept, "startsOn"),
            ends_on: text(&kept, "endsOn"),
            start_time: text(&kept, "startTime"),
            end_time: text(&kept, "endTime"),
            closes_on: text(&kept, "closesOn"),
            capacity: match kept.field("capacity") {
                Field::Missing => Change::Keep,
                Field::Null => Change::Clear,
                Field::Set(value) => value.as_i64().map_or(Change::Clear, Change::Set),
            },
            club_id: text(&kept, "clubId"),
        })
    }

    /// The event as it will stand: `was` with this change applied, then judged as a whole.
    ///
    /// # Errors
    ///
    /// The first thing wrong with the result.
    pub(super) fn apply(self, was: EventFields) -> Result<EventFields, EventError> {
        let capacity = match self.capacity {
            Change::Keep => was.capacity,
            Change::Clear => None,
            Change::Set(places) => check_capacity(Some(places))?,
        };
        let optional = |change: Change<String>, was: Option<String>| match change {
            Change::Keep => was,
            Change::Clear => None,
            Change::Set(value) => Some(value),
        };
        let starts_on = self.starts_on.onto(was.starts_on.clone(), String::new());
        // An event given only a start is a one-day event.
        let ends_on = match self.ends_on {
            Change::Keep if was.ends_on.is_empty() => starts_on.clone(),
            other => other.onto(was.ends_on, String::new()),
        };
        check_event(EventFields {
            title: self.title.onto(was.title, String::new()),
            kind: self.kind.onto(was.kind, String::new()),
            description: self.description.onto(was.description, String::new()),
            venue: self.venue.onto(was.venue, String::new()),
            audience: self.audience.onto(was.audience, String::new()),
            starts_on,
            ends_on,
            start_time: optional(self.start_time, was.start_time),
            end_time: optional(self.end_time, was.end_time),
            capacity,
            closes_on: optional(self.closes_on, was.closes_on),
        })
    }
}

/// A new event starts from these.
pub(super) fn defaults() -> EventFields {
    EventFields {
        kind: "event".to_owned(),
        audience: "everyone".to_owned(),
        ..EventFields::default()
    }
}

/// What the rules said, as the answer to the request.
pub(super) fn refuse(error: &EventError) -> AppError {
    match error.kind() {
        Refusal::Invalid => ApiError::invalid(error.to_string()),
        Refusal::Conflict => ApiError::conflict(error.code(), error.to_string()),
    }
    .into()
}

/// A club's body: its name, when it meets, its places and its advisor.
#[derive(Debug)]
pub(super) struct ClubBody {
    pub(super) name: Change<String>,
    pub(super) description: Change<String>,
    pub(super) meets: Change<String>,
    pub(super) capacity: Change<i64>,
    pub(super) advisor_id: Change<String>,
}

const CLUB_RULES: [(&str, Rule); 5] = [
    ("name", Rule::Text(CLUB_NAME_MAX * 4)),
    ("description", Rule::Text(DESCRIPTION_MAX * 4)),
    ("meets", Rule::Text(MEETS_MAX * 4)),
    ("capacity", Rule::Whole),
    ("advisorId", Rule::Text(64)),
];

impl ClubBody {
    /// Reads the body of a club create or update.
    ///
    /// # Errors
    ///
    /// The first field that is not the kind of value it should be.
    pub(super) fn read(body: &Value) -> Result<Self, ApiError> {
        let kept = check(body, &CLUB_RULES)?;
        Ok(Self {
            name: text(&kept, "name"),
            description: text(&kept, "description"),
            meets: text(&kept, "meets"),
            capacity: match kept.field("capacity") {
                Field::Missing => Change::Keep,
                Field::Null => Change::Clear,
                Field::Set(value) => value.as_i64().map_or(Change::Clear, Change::Set),
            },
            advisor_id: text(&kept, "advisorId"),
        })
    }
}

/// What a club will hold after a change, each part judged.
#[derive(Debug, PartialEq, Eq)]
pub(super) struct ClubFields {
    pub(super) name: String,
    pub(super) description: String,
    pub(super) meets: String,
    pub(super) capacity: Option<i32>,
}

impl ClubBody {
    /// The club as it will stand: `was` with this change applied, then checked.
    ///
    /// # Errors
    ///
    /// The first thing wrong with the result.
    pub(super) fn apply(&self, was: ClubFields) -> Result<ClubFields, EventError> {
        let set = |change: &Change<String>, was: String| match change {
            Change::Keep => was,
            Change::Clear => String::new(),
            Change::Set(value) => value.clone(),
        };
        let capacity = match &self.capacity {
            Change::Keep => was.capacity,
            Change::Clear => None,
            Change::Set(places) => check_capacity(Some(*places))?,
        };
        let description = set(&self.description, was.description);
        if description.encode_utf16().count() > DESCRIPTION_MAX {
            return Err(EventError::TextTooLong {
                what: "description",
                max: DESCRIPTION_MAX,
            });
        }
        Ok(ClubFields {
            name: check_club_name(&set(&self.name, was.name))?,
            description: description.trim().to_owned(),
            meets: check_meets(&set(&self.meets, was.meets))?,
            capacity,
        })
    }
}
