//! Spreadsheet imports: how a row is read, how rows are set against what the institution already
//! has, and the report a person is shown. These are the rules of `legacy/src/bulk` and of the
//! student import; nothing here reads a database or a clock (the current year is passed in).
//!
//! A row reader is given one raw row (loose JSON a spreadsheet produced) and answers a row to add
//! or the sentence that says what is wrong with it. Sentences keep the `{concept}` placeholders of
//! the legacy; anything a person typed that goes into one is passed through
//! [`domain_core::text::escape_braces`], as the legacy `template` tag did.

// The callers build their maps and sets with the default hasher; being generic over it would only
// make every signature longer.
#![allow(clippy::implicit_hasher)]

mod readers;
mod shared;

pub use readers::applicants::{
    APPLICANTS_MAX_ROWS, ApplicantToAdd, ParsedApplicantRow, StageWord, StoredApplicant,
    applicant_row, plan_applicants, read_applicant_source, read_applicant_stage,
};
pub use readers::fees::{
    DUES_MAX_ROWS, DueToAdd, FEES_MAX_ROWS, FeeToAdd, ParsedDueRow, ParsedFeeRow, due_row, fee_row,
    plan_dues, plan_fees,
};
pub use readers::invites::{
    INVITES_MAX_ROWS, InvitePlan, InviteRole, ParsedInviteRow, invite_row, plan_invites, read_role,
};
pub use readers::people::{
    GUARDIANS_MAX_ROWS, GuardianToAdd, HeldAdult, ParsedGuardianRow, guardian_row, plan_guardians,
};
pub use readers::rows::{
    BOOKS_MAX_ROWS, ParsedBookRow, ParsedSubjectRow, ParsedTransportRow, SUBJECTS_MAX_ROWS,
    TRANSPORT_MAX_ROWS, book_row, loose_words, subject_row, transport_row,
};
pub use readers::students::{ParsedStudentRow, STUDENTS_MAX_ROWS, StudentGuardian, student_row};
pub use shared::cells::{
    Cells, RowProblem, js_number_string, parse_gender, parse_relation, person_cells, read_source,
    split_full_name,
};
pub use shared::checksum::file_checksum;
pub use shared::plan::{
    ClassFind, ERRORS_LISTED, ImportReport, ImportedBefore, Planned, class_named, refuse_repeats,
    report_listing, report_of, require_rows, student_numbered,
};
