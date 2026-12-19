//! Requests: something a person asks the institution for (leave, a certificate, a change to their
//! details) or raises with it (a complaint). Each type has its own decision owners, a service time
//! and a way to be closed, so routing is the same every time.

mod leave;
mod types;

pub use leave::{is_working_day, leave_note, parse_iso_date, school_days};
pub use types::{
    Outcome, RequestType, STATUSES, TYPE_IDS, TYPES, TypeInfo, is_open, is_overdue, request_label,
    request_number, service_days_of, status_label, type_info,
};
