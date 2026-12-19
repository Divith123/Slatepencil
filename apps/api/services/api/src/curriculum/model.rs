//! What the curriculum returns, and the reads its routes share.

use api_contract::ApiError;
use domain_academic::curriculum::Progress;
use serde::Serialize;
use sqlx::{FromRow, PgConnection};
use utoipa::ToSchema;

use crate::{
    error::AppError, extract::access::Access, timetable::staffing::teaching::SectionTeaching,
};

/// `YYYY-MM-DDTHH:MM:SS.mmmZ`.
pub(super) const ISO: &str = "'YYYY-MM-DD\"T\"HH24:MI:SS.MS\"Z\"'";

/// How far a set of topics is taught.
#[derive(Debug, Clone, Copy, Serialize, ToSchema)]
pub struct SyllabusProgress {
    /// Topics in the plan.
    pub total: i64,
    /// Topics covered.
    pub covered: i64,
    /// Past their planned day and not covered yet.
    pub behind: i64,
    /// Planned by today.
    pub due: i64,
}

impl From<Progress> for SyllabusProgress {
    fn from(p: Progress) -> Self {
        Self {
            total: p.total,
            covered: p.covered,
            behind: p.behind,
            due: p.due,
        }
    }
}

/// An id and a name.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct SyllabusNamed {
    /// The id.
    pub id: String,
    /// The name.
    pub name: String,
}

/// An academic year as a syllabus names it.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct SyllabusYear {
    /// The year.
    pub id: String,
    /// Its name.
    pub name: String,
    /// Whether it is closed.
    pub locked: bool,
}

/// One topic of a plan.
#[derive(Debug, Clone, Serialize, ToSchema, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct SyllabusTopic {
    /// The topic row.
    pub id: String,
    /// Kept from one version to the next.
    pub lineage: String,
    /// The unit it belongs to.
    pub unit: String,
    /// Its title.
    pub title: String,
    /// What a learner should be able to do after it.
    pub outcomes: String,
    /// The day it should have been taught by.
    pub planned_by: Option<String>,
    /// How many lessons it takes.
    pub lessons: i32,
}

/// One syllabus as the list shows it.
#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct Syllabus {
    /// The syllabus.
    pub id: String,
    /// The academic year.
    pub year: SyllabusYear,
    /// The class.
    pub class: SyllabusNamed,
    /// The subject.
    pub subject: SyllabusNamed,
    /// The version in force, if one is published.
    pub published: Option<i32>,
    /// Whether there is a draft.
    pub has_draft: bool,
    /// Across all its sections.
    pub progress: SyllabusProgress,
    /// How many sections it is taught to.
    pub section_count: usize,
    /// When it last changed (UTC, ISO 8601).
    pub updated_at: String,
}

/// A syllabus in the list, with whether the person asking teaches it.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct ListedSyllabus {
    /// The syllabus.
    #[serde(flatten)]
    pub syllabus: Syllabus,
    /// Whether the person asking teaches it.
    pub mine: bool,
}

/// One version of the plan.
#[derive(Debug, Clone, Serialize, ToSchema, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct SyllabusVersion {
    /// The version row.
    pub id: String,
    /// Its number.
    pub version: i32,
    /// `draft`, `published` or `superseded`.
    pub status: String,
    /// Its note.
    pub note: String,
    /// How many topics it holds.
    pub topic_count: i64,
    /// Who started it.
    pub created_by_name: String,
    /// When it was published (UTC, ISO 8601).
    pub published_at: Option<String>,
    /// Who published it.
    pub published_by_name: String,
}

/// A topic a section has covered.
#[derive(Debug, Clone, Serialize, ToSchema, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct SyllabusCoverage {
    /// The topic's lineage.
    pub lineage: String,
    /// The day it was taught.
    pub covered_on: String,
    /// Who marked it.
    pub marked_by_name: String,
    /// Its note.
    pub note: String,
}

/// Where one section stands against the plan in force.
#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct SyllabusSectionProgress {
    /// The section, or none for a class taught without sections.
    pub section_id: Option<String>,
    /// Its name.
    pub name: String,
    /// Who teaches this subject to it, from the timetable.
    pub teachers: Vec<String>,
    /// Where it stands.
    pub progress: SyllabusProgress,
    /// The topics it has covered.
    pub covered: Vec<SyllabusCoverage>,
    /// Whether the person asking may mark topics covered for it.
    pub can_mark: bool,
}

/// The draft plan.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct SyllabusDraft {
    /// The draft's note.
    pub note: String,
    /// Its topics.
    pub topics: Vec<SyllabusTopic>,
}

/// What the person asking may do with a syllabus.
#[derive(Debug, Clone, Copy, Serialize, ToSchema)]
pub struct SyllabusCan {
    /// Write and publish the plan.
    pub plan: bool,
    /// Remove the syllabus.
    pub remove: bool,
}

/// One syllabus: the plan in force, its versions and each section's progress.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct SyllabusDetail {
    /// The syllabus as the list shows it.
    #[serde(flatten)]
    pub syllabus: Syllabus,
    /// The topics of the version in force, in order.
    pub topics: Vec<SyllabusTopic>,
    /// The draft, for those who may change the plan.
    pub draft: Option<SyllabusDraft>,
    /// Every version, newest first.
    pub versions: Vec<SyllabusVersion>,
    /// Each section's progress.
    pub sections: Vec<SyllabusSectionProgress>,
    /// Today where the institution is.
    pub today: String,
    /// What the person asking may do.
    pub can: SyllabusCan,
}

/// One syllabus in an envelope.
#[derive(Debug, Serialize, ToSchema)]
pub struct SyllabusEnvelope {
    /// The syllabus.
    pub syllabus: SyllabusDetail,
}

/// An academic year as the curriculum reads it.
#[derive(Debug, Clone, FromRow)]
pub(super) struct Year {
    pub(super) id: String,
    pub(super) name: String,
    pub(super) start_date: String,
    pub(super) end_date: String,
    pub(super) locked: bool,
}

impl Year {
    pub(super) fn reference(&self) -> SyllabusYear {
        SyllabusYear {
            id: self.id.clone(),
            name: self.name.clone(),
            locked: self.locked,
        }
    }

    /// 409 once the year is closed.
    pub(super) fn editable(&self) -> Result<(), AppError> {
        if self.locked {
            Err(ApiError::conflict(
                "year-closed",
                "This {academicYear} is closed. Reopen it to make changes.",
            )
            .into())
        } else {
            Ok(())
        }
    }
}

/// A syllabus of this institution with its year, class and subject.
#[derive(Debug, Clone, FromRow)]
pub(super) struct Read {
    pub(super) id: String,
    pub(super) class_id: String,
    pub(super) class_name: String,
    pub(super) subject_id: String,
    pub(super) subject_name: String,
    pub(super) published_version: Option<i32>,
    pub(super) updated_at: String,
    year_id: String,
    year_name: String,
    start_date: String,
    end_date: String,
    locked: bool,
}

impl Read {
    /// The academic year the syllabus belongs to.
    pub(super) fn year(&self) -> Year {
        Year {
            id: self.year_id.clone(),
            name: self.year_name.clone(),
            start_date: self.start_date.clone(),
            end_date: self.end_date.clone(),
            locked: self.locked,
        }
    }
}

pub(super) const READ_SELECT: &str = "select s.id, s.class_id, c.name as class_name, s.subject_id, sub.name as subject_name,
        s.published_version, to_char(s.updated_at, 'YYYY-MM-DD\"T\"HH24:MI:SS.MS\"Z\"') as updated_at,
        y.id as year_id, y.name as year_name, y.start_date::text as start_date, y.end_date::text as end_date,
        (y.closed_at is not null and y.reopened_at is null) as locked
   from syllabus s
   join academic_year y on y.id = s.academic_year_id
   join school_class c on c.id = s.class_id
   join subject sub on sub.id = s.subject_id";

/// Those who run the institution's teaching: they plan and mark any syllabus.
pub(super) fn oversees(access: &Access) -> bool {
    authz::can(&access.role, "curriculum.delete")
}

/// Whether this person writes and publishes the plan: they teach it, or they oversee.
pub(super) fn may_plan(access: &Access, teaching: &[SectionTeaching]) -> bool {
    authz::can(&access.role, "curriculum.edit")
        && (oversees(access)
            || teaching
                .iter()
                .any(|s| s.teachers.iter().any(|(id, _)| *id == access.member_id)))
}

/// Whether this person marks topics taught to a section: they teach it, or they oversee.
pub(super) fn may_mark(access: &Access, section: &SectionTeaching) -> bool {
    authz::can(&access.role, "curriculum.edit")
        && (oversees(access)
            || section
                .teachers
                .iter()
                .any(|(id, _)| *id == access.member_id))
}

pub(super) fn syllabus_missing() -> AppError {
    ApiError::not_found("That syllabus was not found.").into()
}

/// A syllabus of this institution, or a 404.
pub(super) async fn find(
    conn: &mut PgConnection,
    workspace: &str,
    id: &str,
) -> Result<Read, AppError> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "{READ_SELECT} where s.id = $1 and s.workspace_id = $2"
    )))
    .bind(id)
    .bind(workspace)
    .fetch_optional(conn)
    .await?
    .ok_or_else(syllabus_missing)
}

/// The topics of a version, in order.
pub(super) async fn topics_of(
    conn: &mut PgConnection,
    version_id: &str,
) -> Result<Vec<SyllabusTopic>, AppError> {
    Ok(sqlx::query_as(
        "select id, lineage, unit, title, outcomes, planned_by::text as planned_by, lessons
           from syllabus_topic where version_id = $1 order by position",
    )
    .bind(version_id)
    .fetch_all(conn)
    .await?)
}
