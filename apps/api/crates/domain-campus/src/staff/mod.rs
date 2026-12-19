//! The staff register's rules: the words people use for a type of work, a status and a gender, one
//! spreadsheet row read into a staff member, and how a change to a record is worded on its timeline.
//!
//! The legacy behaviour is `legacy/src/staff/staff-fields.ts`, `staff-import-rows.ts` and
//! `legacy/src/records/changes/{staff,student}-changes.ts`; `parity/gen/staff.ts` replays it.

mod changes;
mod fields;
mod import_row;

pub use changes::{FieldChange, StaffView, describe_changes, staff_changes};
pub use fields::{Word, parse_category, parse_gender, parse_status};
pub use import_row::{ImportedStaff, RowRead, STAFF_IMPORT_MAX_ROWS, parse_staff_row};
