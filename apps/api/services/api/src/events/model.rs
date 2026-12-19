//! What an event, a registration and a club look like to the person asking.

use domain_institution::events::{EventPhase, phase_of};
use serde::Serialize;
use sqlx::FromRow;
use utoipa::ToSchema;

use crate::extract::access::Access;

pub(super) const GONE: &str = "That event was not found.";
pub(super) const CLUB_GONE: &str = "That club was not found.";

/// An event as the web and mobile apps render it.
#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct SchoolEvent {
    /// The event.
    pub id: String,
    /// What it is called.
    pub title: String,
    /// `event` or `competition`.
    pub kind: String,
    /// What happens.
    pub description: String,
    /// Where.
    pub venue: String,
    /// `everyone`, `students` or `staff`.
    pub audience: String,
    /// The first day, `YYYY-MM-DD`.
    pub starts_on: String,
    /// The last day, `YYYY-MM-DD`.
    pub ends_on: String,
    /// `HH:MM`, or null for an all-day event.
    pub start_time: Option<String>,
    /// `HH:MM`, or null.
    pub end_time: Option<String>,
    /// The places on offer, or null for no limit.
    pub capacity: Option<i32>,
    /// The last day to register, or null for until it ends.
    pub closes_on: Option<String>,
    /// `draft`, `upcoming`, `underway`, `ended` or `cancelled`.
    pub phase: &'static str,
    /// Why it was called off, once it was.
    pub cancel_reason: String,
    /// The club that runs it, if one does.
    pub club: Option<ClubRef>,
    /// How many hold a place.
    pub registered: i64,
    /// How many wait for one.
    pub waitlisted: i64,
    /// How many of those with a place were marked present.
    pub present: i64,
    /// Who wrote it.
    pub created_by_name: String,
    /// Counts up each time the details change.
    pub revision: i32,
    /// Whether the person asking may change it.
    pub can_edit: bool,
    /// Whether the person asking may delete it.
    pub can_delete: bool,
}

/// A club, named where an event refers to one.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct ClubRef {
    /// The club.
    pub id: String,
    /// Its name.
    pub name: String,
}

/// `{ "event": … }`.
#[derive(Debug, Serialize, ToSchema)]
pub struct SchoolEventEnvelope {
    /// The event.
    pub event: SchoolEvent,
}

/// A page of events.
#[derive(Debug, Serialize, ToSchema)]
pub struct SchoolEventList {
    /// The events on this page.
    pub events: Vec<SchoolEvent>,
    /// How many match in all.
    pub total: i64,
}

/// An event as stored, with the counts the list shows.
#[derive(Debug, FromRow)]
pub(super) struct Row {
    pub(super) id: String,
    pub(super) title: String,
    pub(super) kind: String,
    pub(super) description: String,
    pub(super) venue: String,
    pub(super) audience: String,
    pub(super) starts_on: String,
    pub(super) ends_on: String,
    pub(super) start_time: Option<String>,
    pub(super) end_time: Option<String>,
    pub(super) capacity: Option<i32>,
    pub(super) closes_on: Option<String>,
    pub(super) status: String,
    pub(super) cancel_reason: String,
    pub(super) club_id: Option<String>,
    pub(super) club_name: Option<String>,
    pub(super) registered: i64,
    pub(super) waitlisted: i64,
    pub(super) present: i64,
    pub(super) created_by_name: String,
    pub(super) revision: i32,
}

/// The select list for [`Row`] over `event e`, with the counts as subselects.
pub(super) const COLUMNS: &str = "e.id, e.title, e.kind, e.description, e.venue, e.audience,
    e.starts_on::text as starts_on, e.ends_on::text as ends_on, e.start_time, e.end_time, e.capacity,
    e.closes_on::text as closes_on, e.status, e.cancel_reason, e.club_id, c.name as club_name,
    (select count(*) from event_registration r where r.event_id = e.id and r.status = 'registered') as registered,
    (select count(*) from event_registration r where r.event_id = e.id and r.status = 'waitlisted') as waitlisted,
    (select count(*) from event_registration r where r.event_id = e.id and r.checked_in_at is not null) as present,
    e.created_by_name, e.revision";

/// The join [`COLUMNS`] needs.
pub(super) const FROM: &str = "event e left join club c on c.id = e.club_id";

/// Whether the person may change events.
pub(super) fn may_edit(access: &Access) -> bool {
    authz::roles::can(&access.role, "events.edit")
}

/// Whether the person may delete events.
pub(super) fn may_delete(access: &Access) -> bool {
    authz::roles::can(&access.role, "events.delete")
}

impl Row {
    /// The phase it is in on `today`.
    pub(super) fn phase(&self, today: &str) -> EventPhase {
        phase_of(&self.status, &self.starts_on, &self.ends_on, today)
    }

    /// The wire shape, for the person asking.
    pub(super) fn present(self, access: &Access, today: &str) -> SchoolEvent {
        let phase = self.phase(today);
        SchoolEvent {
            id: self.id,
            title: self.title,
            kind: self.kind,
            description: self.description,
            venue: self.venue,
            audience: self.audience,
            starts_on: self.starts_on,
            ends_on: self.ends_on,
            start_time: self.start_time,
            end_time: self.end_time,
            capacity: self.capacity,
            closes_on: self.closes_on,
            phase: phase.as_str(),
            cancel_reason: self.cancel_reason,
            club: self
                .club_id
                .zip(self.club_name)
                .map(|(id, name)| ClubRef { id, name }),
            registered: self.registered,
            waitlisted: self.waitlisted,
            present: self.present,
            created_by_name: self.created_by_name,
            revision: self.revision,
            can_edit: may_edit(access) && domain_institution::events::can_edit(phase).is_ok(),
            can_delete: may_delete(access) && domain_institution::events::can_delete(phase).is_ok(),
        }
    }
}

/// A person holding a place, or waiting for one.
#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct EventRegistration {
    /// The registration.
    pub id: String,
    /// `student` or `staff`.
    pub kind: &'static str,
    /// The student's or staff member's own record.
    pub person_id: String,
    /// Their name.
    pub name: String,
    /// The admission number or employee id.
    pub reference: String,
    /// The class a student is in, or the designation of a staff member.
    pub detail: String,
    /// `registered` or `waitlisted`.
    pub status: String,
    /// When they were marked present, once they were.
    pub checked_in_at: Option<String>,
    /// When they registered.
    pub created_at: String,
}

/// The people registered for an event.
#[derive(Debug, Serialize, ToSchema)]
pub struct EventRegistrationList {
    /// In the order they registered.
    pub registrations: Vec<EventRegistration>,
    /// How many hold a place.
    pub registered: i64,
    /// How many wait for one.
    pub waitlisted: i64,
}

/// `{ "registration": … }`.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct EventRegistrationEnvelope {
    /// The registration.
    pub registration: EventRegistration,
}

/// What registering or removing a person did to the list.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct EventRegistrationOutcome {
    /// The registered person's entry; none when someone was removed.
    pub registration: Option<EventRegistration>,
    /// How many people were moved from the waiting list into a place.
    pub promoted: i64,
}

/// A registration as stored, with the person it points at.
#[derive(Debug, FromRow)]
pub(super) struct EventRegistrationRow {
    pub(super) id: String,
    pub(super) kind: String,
    pub(super) person_id: String,
    pub(super) name: String,
    pub(super) reference: String,
    pub(super) detail: String,
    pub(super) status: String,
    pub(super) checked_in_at: Option<String>,
    pub(super) created_at: String,
}

/// The select list for [`EventRegistrationRow`] over `event_registration r`, with the person joined.
pub(super) const REGISTRATION_COLUMNS: &str = "r.id,
    case when r.student_id is not null then 'student' else 'staff' end as kind,
    coalesce(r.student_id, r.staff_id) as person_id,
    trim(coalesce(s.first_name || ' ' || s.last_name, m.first_name || ' ' || m.last_name)) as name,
    coalesce(s.admission_number, m.employee_id, '') as reference,
    coalesce(k.name, m.designation, '') as detail,
    r.status, to_char(r.checked_in_at, 'YYYY-MM-DD\"T\"HH24:MI:SS.MS\"Z\"') as checked_in_at,
    to_char(r.created_at, 'YYYY-MM-DD\"T\"HH24:MI:SS.MS\"Z\"') as created_at";

/// The joins [`REGISTRATION_COLUMNS`] needs.
pub(super) const REGISTRATION_FROM: &str = "event_registration r
    left join student s on s.id = r.student_id
    left join school_class k on k.id = s.class_id
    left join staff_member m on m.id = r.staff_id";

impl From<EventRegistrationRow> for EventRegistration {
    fn from(row: EventRegistrationRow) -> Self {
        Self {
            id: row.id,
            kind: if row.kind == "student" {
                "student"
            } else {
                "staff"
            },
            person_id: row.person_id,
            name: row.name,
            reference: row.reference,
            detail: row.detail,
            status: row.status,
            checked_in_at: row.checked_in_at,
            created_at: row.created_at,
        }
    }
}
