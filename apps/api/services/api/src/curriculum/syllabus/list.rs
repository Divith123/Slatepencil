//! The syllabi of a year, each with how far it is taught, and the lessons that have none yet.

use std::collections::{HashMap, HashSet};

use axum::{Json, extract::State};
use domain_academic::curriculum::{progress_of, sum_progress};
use persistence::tenant::TenantTx;
use serde::Serialize;
use sqlx::FromRow;
use utoipa::ToSchema;

use crate::curriculum::{
    input,
    model::{ListedSyllabus, READ_SELECT, Read, SyllabusYear, oversees},
    policy::CurriculumView,
    syllabus::read::{present, year_of},
};
use crate::{
    error::AppError,
    extract::access::Permitted,
    http::{Params, query_object},
    shared::workspace_now,
    state::AppState,
    timetable::staffing::teaching::taught_by,
};

/// A year, as the year picker lists it.
#[derive(Debug, Serialize, ToSchema, FromRow)]
pub struct SyllabusYearChoice {
    /// The year.
    pub id: String,
    /// Its name.
    pub name: String,
    /// `current`, `upcoming`, `past`…
    pub status: String,
}

/// A class and subject the timetable teaches that have no syllabus yet.
#[derive(Debug, Serialize, ToSchema, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct SyllabusToPlan {
    /// The class.
    pub class_id: String,
    /// Its name.
    pub class_name: String,
    /// The subject.
    pub subject_id: String,
    /// Its name.
    pub subject_name: String,
}

/// The syllabi of a year.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct SyllabusList {
    /// The year shown (the one asked for, the current one, or the latest).
    pub year: Option<SyllabusYear>,
    /// Every year.
    pub years: Vec<SyllabusYearChoice>,
    /// The syllabi, by class and subject.
    pub syllabi: Vec<ListedSyllabus>,
    /// Lessons on the timetable with no syllabus this year yet.
    pub to_plan: Vec<SyllabusToPlan>,
}

/// The syllabi of a year, each with how far it is taught.
#[utoipa::path(
    get,
    path = "/v1/curriculum",
    tag = "curriculum",
    params(("yearId" = Option<String>, Query, description = "The year; the current one when left out")),
    responses(
        (status = 200, body = SyllabusList),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::curriculum) async fn list(
    State(state): State<AppState>,
    access: Permitted<CurriculumView>,
    params: Params,
) -> Result<Json<SyllabusList>, AppError> {
    let query = input::query(&query_object(&params))?;
    let ws = &access.workspace_id;
    let mut tx = TenantTx::begin(&state.pool, ws).await?;
    let conn = tx.conn();
    let year = year_of(conn, ws, query.text("yearId")).await?;
    let years: Vec<SyllabusYearChoice> = sqlx::query_as(
        "select id, name, status from academic_year where workspace_id = $1 order by start_date desc, id",
    )
    .bind(ws)
    .fetch_all(&mut *conn)
    .await?;
    let today = workspace_now::today(conn, ws).await?;
    let Some(year) = year else {
        return Ok(Json(SyllabusList {
            year: None,
            years,
            syllabi: Vec::new(),
            to_plan: Vec::new(),
        }));
    };
    let rows: Vec<Read> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "{READ_SELECT} where s.workspace_id = $1 and s.academic_year_id = $2
          order by c.position, c.name, sub.name, s.id"
    )))
    .bind(ws)
    .bind(&year.id)
    .fetch_all(&mut *conn)
    .await?;
    let syllabi = listed(conn, &access, &rows, &today).await?;
    let to_plan = if year.locked {
        Vec::new()
    } else {
        to_plan(conn, &access, &rows).await?
    };
    Ok(Json(SyllabusList {
        year: Some(year.reference()),
        years,
        syllabi,
        to_plan,
    }))
}

/// The syllabi with how far each is taught, against today.
async fn listed(
    conn: &mut sqlx::PgConnection,
    access: &crate::extract::access::Access,
    rows: &[Read],
    today: &str,
) -> Result<Vec<ListedSyllabus>, AppError> {
    let ws = &access.workspace_id;
    let ids: Vec<&str> = rows.iter().map(|r| r.id.as_str()).collect();
    let mut class_ids: Vec<String> = rows.iter().map(|r| r.class_id.clone()).collect();
    class_ids.sort_unstable();
    class_ids.dedup();
    let topics: Vec<(String, String, Option<String>)> = sqlx::query_as(
        "select v.syllabus_id, t.lineage, t.planned_by::text
           from syllabus_topic t join syllabus_version v on v.id = t.version_id
          where v.syllabus_id = any($1) and v.status = 'published'",
    )
    .bind(&ids)
    .fetch_all(&mut *conn)
    .await?;
    let coverage: Vec<(String, Option<String>, String)> = sqlx::query_as(
        "select syllabus_id, section_id, lineage from syllabus_coverage where syllabus_id = any($1)",
    )
    .bind(&ids)
    .fetch_all(&mut *conn)
    .await?;
    let sections: Vec<(String, String)> = sqlx::query_as(
        "select id, class_id from class_section where class_id = any($1) order by name, id",
    )
    .bind(&class_ids)
    .fetch_all(&mut *conn)
    .await?;
    let drafts: HashSet<String> = sqlx::query_scalar(
        "select syllabus_id from syllabus_version where syllabus_id = any($1) and status = 'draft'",
    )
    .bind(&ids)
    .fetch_all(&mut *conn)
    .await?
    .into_iter()
    .collect();
    let mine = taught_by(conn, ws, &access.member_id, &class_ids).await?;
    let mut by_syllabus: HashMap<&str, Vec<(&str, Option<&str>)>> = HashMap::new();
    for (syllabus, lineage, planned_by) in &topics {
        by_syllabus
            .entry(syllabus.as_str())
            .or_default()
            .push((lineage.as_str(), planned_by.as_deref()));
    }
    Ok(rows
        .iter()
        .map(|read| {
            let own = by_syllabus
                .get(read.id.as_str())
                .map_or(&[][..], Vec::as_slice);
            let found: Vec<Option<&str>> = sections
                .iter()
                .filter(|(_, class)| *class == read.class_id)
                .map(|(id, _)| Some(id.as_str()))
                .collect();
            let parts = if found.is_empty() { vec![None] } else { found };
            let progress = sum_progress(
                &parts
                    .iter()
                    .map(|section| {
                        let covered: HashSet<&str> = coverage
                            .iter()
                            .filter(|(s, sec, _)| *s == read.id && sec.as_deref() == *section)
                            .map(|(_, _, lineage)| lineage.as_str())
                            .collect();
                        progress_of(own, &covered, today)
                    })
                    .collect::<Vec<_>>(),
            );
            ListedSyllabus {
                syllabus: present(read, progress, parts.len(), drafts.contains(&read.id)),
                mine: mine.contains(&format!("{}:{}", read.class_id, read.subject_id)),
            }
        })
        .collect())
}

/// The lessons on the timetable that have no syllabus this year yet, as class and subject: the
/// person's own, or every one for someone who oversees teaching.
async fn to_plan(
    conn: &mut sqlx::PgConnection,
    access: &crate::extract::access::Access,
    existing: &[Read],
) -> Result<Vec<SyllabusToPlan>, AppError> {
    if !authz::can(&access.role, "curriculum.edit") {
        return Ok(Vec::new());
    }
    let pairs: Vec<SyllabusToPlan> = sqlx::query_as(
        "select distinct e.class_id, c.name as class_name, e.subject_id, s.name as subject_name
           from timetable_entry e
           join school_class c on c.id = e.class_id
           join subject s on s.id = e.subject_id
          where e.workspace_id = $1 and ($2 or e.teacher_id = $3)
          order by c.name, s.name, e.class_id, e.subject_id",
    )
    .bind(&access.workspace_id)
    .bind(oversees(access))
    .bind(&access.member_id)
    .fetch_all(conn)
    .await?;
    let taken: HashSet<(&str, &str)> = existing
        .iter()
        .map(|r| (r.class_id.as_str(), r.subject_id.as_str()))
        .collect();
    Ok(pairs
        .into_iter()
        .filter(|p| !taken.contains(&(p.class_id.as_str(), p.subject_id.as_str())))
        .collect())
}
