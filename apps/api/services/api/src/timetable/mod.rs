//! Periods, slots and substitutions: the weekly timetable, the cover for one date, the periods of
//! the school day and the subjects taught.

pub mod input;
mod model;
mod policy;
pub(crate) mod staffing;
mod substitution;
pub mod week;

use utoipa_axum::{router::OpenApiRouter, routes};

pub use model::{
    TimetableEntry, TimetablePeriod, TimetablePerson, TimetableSubject, TimetableSubjectRef,
};
pub use staffing::roster::{
    TimetableClash, TimetableClashList, TimetableTeacher, TimetableTeacherEntry,
    TimetableTeacherGrid, TimetableTeacherList,
};
pub use staffing::subjects::{TimetableSubjectEnvelope, TimetableSubjectList};
pub use substitution::cover::{
    CoverArrangement, CoverBusy, CoverDay, CoverLesson, CoverLessonEnvelope,
};
pub use week::grid::{
    BusyRoom, BusyTeacher, ClassGrid, SlotView, TimetableEntryEnvelope, TimetableSetup,
};
pub use week::periods::{TimetablePeriodEnvelope, TimetablePeriodList, TimetableRemoved};
pub use week::place::ClassPlace;

use crate::state::AppState;

/// The timetable routes.
pub fn routes() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(week::grid::setup))
        .routes(routes!(week::grid::class_grid))
        .routes(routes!(week::grid::slot, week::slot::save_slot))
        .routes(routes!(week::slot::clear_slot))
        .routes(routes!(staffing::roster::clashes))
        .routes(routes!(staffing::roster::teachers))
        .routes(routes!(staffing::roster::teacher_grid))
        .routes(routes!(
            substitution::cover::day,
            substitution::cover_write::arrange
        ))
        .routes(routes!(substitution::cover_write::clear))
        .routes(routes!(week::periods::list, week::periods::create))
        .routes(routes!(week::periods::generate))
        .routes(routes!(week::periods::update, week::periods::remove))
        .routes(routes!(
            staffing::subjects::list,
            staffing::subjects::create
        ))
        .routes(routes!(
            staffing::subjects::update,
            staffing::subjects::remove
        ))
}
