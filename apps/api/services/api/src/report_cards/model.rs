//! The reads every report-card route shares: the group, the year and term, the roster, the remarks
//! and the release.

use api_contract::ApiError;
use domain_core::names::full_name;
use serde::Serialize;
use sqlx::{FromRow, PgConnection};
use utoipa::ToSchema;

use crate::{error::AppError, shared::workspace_now};

/// A stretch of time: a year or a term.
#[derive(Debug, Clone, Serialize, ToSchema, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct ReportCardTerm {
    /// Its id.
    pub id: String,
    /// Its name.
    pub name: String,
    /// First day.
    pub start_date: String,
    /// Last day.
    pub end_date: String,
}

/// A year as the overview shows it.
#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ReportCardYear {
    /// Its id.
    pub id: String,
    /// Its name.
    pub name: String,
    /// First day.
    pub start_date: String,
    /// Last day.
    pub end_date: String,
    /// `upcoming`, `current`, `completed` or `archived`.
    pub status: String,
    /// The year is closed: its cards cannot change until it is reopened.
    pub locked: bool,
}

/// The year, and the term within it if one was asked for, that a report card covers.
#[derive(Debug, Clone)]
pub(super) struct Scope {
    pub(super) year: ReportCardYear,
    pub(super) term: Option<ReportCardTerm>,
}

#[derive(FromRow)]
struct YearRow {
    id: String,
    name: String,
    start_date: String,
    end_date: String,
    status: String,
    locked: bool,
}

/// The year asked for, or the one running, or the latest there is; and the term within it.
pub(super) async fn scope(
    conn: &mut PgConnection,
    workspace_id: &str,
    year_id: Option<&str>,
    term_id: Option<&str>,
) -> Result<Scope, AppError> {
    let years: Vec<YearRow> = sqlx::query_as(
        "select id, name, start_date::text as start_date, end_date::text as end_date, status,
                (closed_at is not null and reopened_at is null) as locked
           from academic_year where workspace_id = $1 order by start_date desc, id",
    )
    .bind(workspace_id)
    .fetch_all(&mut *conn)
    .await?;
    let year_id = year_id.filter(|y| !y.is_empty());
    let found = if let Some(id) = year_id {
        years.into_iter().find(|y| y.id == id)
    } else {
        let at = years
            .iter()
            .position(|y| y.status == "current")
            .unwrap_or(0);
        years.into_iter().nth(at)
    };
    let Some(year) = found else {
        return Err(ApiError::not_found(if year_id.is_some() {
            "That {academicYear} was not found."
        } else {
            "There is no {academicYear} yet."
        })
        .into());
    };
    let term = match term_id.filter(|t| !t.is_empty()) {
        None => None,
        Some(term_id) => Some(
            sqlx::query_as::<_, ReportCardTerm>(
                "select id, name, start_date::text as start_date, end_date::text as end_date
                   from academic_period where id = $1 and academic_year_id = $2",
            )
            .bind(term_id)
            .bind(&year.id)
            .fetch_optional(&mut *conn)
            .await?
            .ok_or_else(|| ApiError::not_found("That {term} was not found in this year."))?,
        ),
    };
    Ok(Scope {
        year: ReportCardYear {
            id: year.id,
            name: year.name,
            start_date: year.start_date,
            end_date: year.end_date,
            status: year.status,
            locked: year.locked,
        },
        term,
    })
}

/// A year closed and not reopened is read-only.
pub(super) fn assert_open(year: &ReportCardYear) -> Result<(), ApiError> {
    if year.locked {
        return Err(ApiError::conflict(
            "year-closed",
            format!(
                "{} is closed. Reopen it to change its {{reportCard.many}}.",
                domain_core::text::escape_braces(&year.name)
            ),
        ));
    }
    Ok(())
}

/// A group of the institution.
#[derive(Debug, Clone, FromRow)]
pub(super) struct Group {
    pub(super) id: String,
    pub(super) name: String,
}

/// The group asked for, or why not: it is needed, and it has to be this institution's.
pub(super) async fn group_of(
    conn: &mut PgConnection,
    workspace_id: &str,
    class_id: Option<&str>,
    first: bool,
) -> Result<Group, AppError> {
    match class_id.filter(|c| !c.is_empty()) {
        None if first => sqlx::query_as(
            "select id, name from school_class where workspace_id = $1 order by position, name, id limit 1",
        )
        .bind(workspace_id)
        .fetch_optional(conn)
        .await?
        .ok_or_else(|| ApiError::not_found("There are no {group.many} yet.").into()),
        None => Err(ApiError::invalid("Choose a group.").into()),
        Some(id) => sqlx::query_as("select id, name from school_class where id = $1 and workspace_id = $2")
            .bind(id)
            .bind(workspace_id)
            .fetch_optional(conn)
            .await?
            .ok_or_else(|| ApiError::not_found("That group was not found.").into()),
    }
}

/// A student who gets a card.
#[derive(Debug, Clone)]
pub(super) struct Rostered {
    pub(super) id: String,
    pub(super) name: String,
    pub(super) admission_number: Option<String>,
    pub(super) date_of_birth: Option<String>,
    pub(super) section_name: Option<String>,
}

#[derive(FromRow)]
struct RosterRow {
    id: String,
    first_name: String,
    last_name: Option<String>,
    admission_number: Option<String>,
    date_of_birth: Option<String>,
    section_name: Option<String>,
}

/// Who a group's report cards are for: those in it now, or those who sat its exams once its year has
/// closed, by name.
pub(super) async fn roster(
    conn: &mut PgConnection,
    workspace_id: &str,
    class_id: &str,
    year: &ReportCardYear,
) -> Result<Vec<Rostered>, sqlx::Error> {
    let frozen = matches!(year.status.as_str(), "completed" | "archived");
    let rows: Vec<RosterRow> = if frozen {
        sqlx::query_as(
            "select distinct s.id, s.first_name, s.last_name, s.admission_number, s.date_of_birth::text as date_of_birth,
                    sy.section_name
               from student s
               join exam_student es on es.student_id = s.id
               join exam e on e.id = es.exam_id
               left join student_year sy on sy.student_id = s.id and sy.academic_year_id = $3
              where s.workspace_id = $1 and e.class_id = $2 and e.academic_year_id = $3",
        )
        .bind(workspace_id)
        .bind(class_id)
        .bind(&year.id)
        .fetch_all(conn)
        .await?
    } else {
        sqlx::query_as(
            "select s.id, s.first_name, s.last_name, s.admission_number, s.date_of_birth::text as date_of_birth,
                    cs.name as section_name
               from student s left join class_section cs on cs.id = s.section_id
              where s.workspace_id = $1 and s.class_id = $2 and s.status = 'active'",
        )
        .bind(workspace_id)
        .bind(class_id)
        .fetch_all(conn)
        .await?
    };
    let mut roster: Vec<Rostered> = rows
        .into_iter()
        .map(|r| Rostered {
            name: full_name(&r.first_name, r.last_name.as_deref()),
            id: r.id,
            admission_number: r.admission_number,
            date_of_birth: r.date_of_birth,
            section_name: r.section_name.filter(|s| !s.is_empty()),
        })
        .collect();
    roster.sort_by(|a, b| {
        domain_core::names::compare_names(&a.name, &b.name).then_with(|| a.id.cmp(&b.id))
    });
    Ok(roster)
}

/// What the teacher and the head wrote on one student's card.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, ToSchema, FromRow)]
pub struct ReportCardRemarks {
    /// The teacher's remark.
    pub teacher: String,
    /// The head's remark.
    pub principal: String,
}

/// The remarks written for a year or term, by student.
pub(super) async fn remarks_of(
    conn: &mut PgConnection,
    year_id: &str,
    term_id: Option<&str>,
) -> Result<Vec<(String, ReportCardRemarks)>, sqlx::Error> {
    let rows: Vec<(String, String, String)> = sqlx::query_as(
        "select student_id, teacher_remark, principal_remark from report_remark
          where academic_year_id = $1 and period_id is not distinct from $2",
    )
    .bind(year_id)
    .bind(term_id)
    .fetch_all(conn)
    .await?;
    Ok(rows
        .into_iter()
        .map(|(id, teacher, principal)| (id, ReportCardRemarks { teacher, principal }))
        .collect())
}

/// Who shared a group's cards, and when.
#[derive(Debug, Clone, Serialize, ToSchema, FromRow)]
pub struct ReportCardReleased {
    /// When.
    pub at: String,
    /// Who.
    pub by: String,
}

/// The row that says a group's cards for a year or term are shared, or nothing.
pub(super) async fn release_of(
    conn: &mut PgConnection,
    class_id: &str,
    year_id: &str,
    term_id: Option<&str>,
) -> Result<Option<ReportCardReleased>, sqlx::Error> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select to_char(released_at, {}) as at, released_by_name as by from report_release
          where class_id = $1 and academic_year_id = $2 and period_id is not distinct from $3",
        crate::questions::ISO
    )))
    .bind(class_id)
    .bind(year_id)
    .bind(term_id)
    .fetch_optional(conn)
    .await
}

/// The days a card's attendance runs over: the term or year, up to today.
pub(super) async fn period(
    conn: &mut PgConnection,
    workspace_id: &str,
    year: &ReportCardYear,
    term: Option<&ReportCardTerm>,
) -> Result<(String, String), sqlx::Error> {
    let today = workspace_now::today(conn, workspace_id).await?;
    let from = term.map_or(&year.start_date, |t| &t.start_date).clone();
    let end = term.map_or(&year.end_date, |t| &t.end_date);
    Ok((
        from,
        domain_academic::report_cards::attendance_end(end, &today).to_owned(),
    ))
}

/// Refuses a student who is not this institution's.
pub(super) async fn assert_student(
    conn: &mut PgConnection,
    workspace_id: &str,
    student_id: &str,
) -> Result<(), AppError> {
    let found: bool = sqlx::query_scalar(
        "select exists (select 1 from student where id = $1 and workspace_id = $2)",
    )
    .bind(student_id)
    .bind(workspace_id)
    .fetch_one(conn)
    .await?;
    if found {
        Ok(())
    } else {
        Err(ApiError::not_found("That {person} was not found.").into())
    }
}
