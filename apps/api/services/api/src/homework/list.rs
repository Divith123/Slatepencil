//! The register of assignments: a page of them, the strip of counts and the subjects work can be
//! set in.

use std::collections::HashMap;

use axum::{Json, extract::State};
use domain_academic::homework::Progress;
use persistence::tenant::TenantTx;
use serde::Serialize;
use sqlx::{FromRow, PgConnection};
use utoipa::ToSchema;

use super::{
    input,
    model::{Homework, HomeworkNamed, WorkProgress, oversees},
    policy::HomeworkView,
};
use crate::{
    error::AppError,
    extract::access::Permitted,
    http::pipe::Kept,
    http::{Page, PageBounds, Params, like_pattern, query_object},
    shared::workspace_now,
    state::AppState,
    timetable::staffing::teaching::taught_by,
};

/// A page of assignments.
#[derive(Debug, Serialize, ToSchema)]
pub struct HomeworkList {
    /// The assignments, by day due.
    pub assignments: Vec<Homework>,
    /// How many match in all.
    pub total: i64,
}

/// The strip on the list.
#[derive(Debug, Serialize, ToSchema)]
pub struct HomeworkCounts {
    /// Assignments not past due yet.
    pub open: i64,
    /// Learners who owe work past its day.
    pub missing: i64,
    /// Hand-ins after the day.
    pub late: i64,
}

/// The subjects work can be set in.
#[derive(Debug, Serialize, ToSchema)]
pub struct HomeworkSubjectChoices {
    /// By name.
    pub subjects: Vec<HomeworkSubjectChoice>,
}

/// One subject.
#[derive(Debug, Serialize, ToSchema, FromRow)]
pub struct HomeworkSubjectChoice {
    /// The subject.
    pub id: String,
    /// Its name.
    pub name: String,
    /// Its short code, or empty.
    pub code: String,
}

#[derive(FromRow)]
struct Row {
    id: String,
    class_id: String,
    class_name: String,
    section_id: Option<String>,
    section_name: Option<String>,
    subject_id: String,
    subject_name: String,
    title: String,
    due_on: String,
    assigned_by_name: String,
}

/// The assignments progress is asked for.
pub(super) struct Asked {
    pub(super) id: String,
    pub(super) class_id: String,
    pub(super) section_id: Option<String>,
    pub(super) due_on: String,
}

/// How the work of these assignments stands, from the roster and what has come in.
pub(super) async fn progress_of(
    conn: &mut PgConnection,
    workspace: &str,
    today: &str,
    rows: &[Asked],
) -> Result<HashMap<String, Progress>, AppError> {
    let mut progress = HashMap::new();
    if rows.is_empty() {
        return Ok(progress);
    }
    let ids: Vec<&str> = rows.iter().map(|r| r.id.as_str()).collect();
    let mut classes: Vec<&str> = rows.iter().map(|r| r.class_id.as_str()).collect();
    classes.sort_unstable();
    classes.dedup();
    let roster: Vec<(String, Option<String>, i64)> = sqlx::query_as(
        "select class_id, section_id, count(*) from student
          where workspace_id = $1 and class_id = any($2) group by class_id, section_id",
    )
    .bind(workspace)
    .bind(&classes)
    .fetch_all(&mut *conn)
    .await?;
    let work: Vec<(String, String, Option<bool>, i64)> = sqlx::query_as(
        "select w.assignment_id, w.state, (w.handed_on > a.due_on) as late, count(*)
           from homework_submission w join homework_assignment a on a.id = w.assignment_id
          where w.workspace_id = $1 and w.assignment_id = any($2)
          group by w.assignment_id, w.state, (w.handed_on > a.due_on)",
    )
    .bind(workspace)
    .bind(&ids)
    .fetch_all(conn)
    .await?;
    let mut tally: HashMap<&str, Progress> = HashMap::new();
    for (assignment, state, late, value) in &work {
        let one = tally.entry(assignment.as_str()).or_default();
        match state.as_str() {
            "submitted" => {
                one.submitted += value;
                if *late == Some(true) {
                    one.late += value;
                }
            }
            "returned" => {
                one.returned += value;
                if *late == Some(true) {
                    one.late += value;
                }
            }
            "excused" => one.excused += value,
            _ => {}
        }
    }
    for row in rows {
        let students: i64 = roster
            .iter()
            .filter(|(class, section, _)| {
                *class == row.class_id && (row.section_id.is_none() || *section == row.section_id)
            })
            .map(|(_, _, n)| n)
            .sum();
        let one = tally.get(row.id.as_str()).copied().unwrap_or_default();
        progress.insert(
            row.id.clone(),
            Progress {
                students,
                missing: if row.due_on.as_str() < today {
                    (students - one.submitted - one.returned - one.excused).max(0)
                } else {
                    0
                },
                ..one
            },
        );
    }
    Ok(progress)
}

const WHERE: &str = "a.workspace_id = $1 and ($2::text is null or a.title ilike $2)
    and ($3::text is null or a.class_id = $3) and ($4::text is null or a.subject_id = $4)
    and ($5::text is null or ($5 = 'upcoming' and a.due_on >= $6::date) or ($5 = 'past' and a.due_on < $6::date))";

/// One page of the assignments the filters keep, and how many they keep in all.
async fn page_of(
    conn: &mut PgConnection,
    workspace: &str,
    query: &Kept,
    today: &str,
    page: Page,
) -> Result<(Vec<Row>, i64), AppError> {
    let pattern = query.text("q").filter(|q| !q.is_empty()).map(like_pattern);
    let due = query.text("due");
    let rows: Vec<Row> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select a.id, a.class_id, c.name as class_name, a.section_id, sec.name as section_name, a.subject_id,
                s.name as subject_name, a.title, a.due_on::text as due_on, a.assigned_by_name
           from homework_assignment a
           join school_class c on c.id = a.class_id
           left join class_section sec on sec.id = a.section_id
           join subject s on s.id = a.subject_id
          where {WHERE}
          order by a.due_on, a.created_at desc, a.id limit $7 offset $8"
    )))
    .bind(workspace)
    .bind(&pattern)
    .bind(query.text("classId"))
    .bind(query.text("subjectId"))
    .bind(due)
    .bind(today)
    .bind(page.limit)
    .bind(page.offset)
    .fetch_all(&mut *conn)
    .await?;
    let total: i64 = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
        "select count(*) from homework_assignment a where {WHERE}"
    )))
    .bind(workspace)
    .bind(&pattern)
    .bind(query.text("classId"))
    .bind(query.text("subjectId"))
    .bind(due)
    .bind(today)
    .fetch_one(conn)
    .await?;
    Ok((rows, total))
}

/// A page of assignments, each with how its work stands, in day order.
#[utoipa::path(
    get,
    path = "/v1/homework",
    tag = "homework",
    params(
        ("q" = Option<String>, Query, description = "Part of a title (at most 80 characters)"),
        ("classId" = Option<String>, Query, description = "One class"),
        ("subjectId" = Option<String>, Query, description = "One subject"),
        ("due" = Option<String>, Query, description = "upcoming or past"),
        ("limit" = Option<i64>, Query, description = "1 to 200, default 100"),
        ("offset" = Option<i64>, Query, description = "Rows to skip"),
    ),
    responses(
        (status = 200, body = HomeworkList),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(super) async fn list(
    State(state): State<AppState>,
    access: Permitted<HomeworkView>,
    params: Params,
) -> Result<Json<HomeworkList>, AppError> {
    let query = input::query(&query_object(&params))?;
    let ws = &access.workspace_id;
    let mut tx = TenantTx::begin(&state.pool, ws).await?;
    let conn = tx.conn();
    let today = workspace_now::today(conn, ws).await?;
    let page = Page::read(
        params.get("limit"),
        params.get("offset"),
        PageBounds::default(),
    );
    let (rows, total) = page_of(conn, ws, &query, &today, page).await?;
    let asked: Vec<Asked> = rows
        .iter()
        .map(|r| Asked {
            id: r.id.clone(),
            class_id: r.class_id.clone(),
            section_id: r.section_id.clone(),
            due_on: r.due_on.clone(),
        })
        .collect();
    let progress = progress_of(conn, ws, &today, &asked).await?;
    let mut classes: Vec<String> = rows.iter().map(|r| r.class_id.clone()).collect();
    classes.sort_unstable();
    classes.dedup();
    let taught = taught_by(conn, ws, &access.member_id, &classes).await?;
    let oversee = oversees(&access);
    let assignments = rows
        .into_iter()
        .map(|row| Homework {
            progress: WorkProgress::from(progress.get(&row.id).copied().unwrap_or_default()),
            mine: oversee || taught.contains(&format!("{}:{}", row.class_id, row.subject_id)),
            id: row.id,
            class: HomeworkNamed {
                id: row.class_id,
                name: row.class_name,
            },
            section: row.section_id.map(|id| HomeworkNamed {
                id,
                name: row.section_name.unwrap_or_default(),
            }),
            subject: HomeworkNamed {
                id: row.subject_id,
                name: row.subject_name,
            },
            title: row.title,
            due_on: row.due_on,
            assigned_by_name: row.assigned_by_name,
        })
        .collect();
    Ok(Json(HomeworkList { assignments, total }))
}

/// Work not past due, learners who owe, hand-ins after the day.
#[utoipa::path(
    get,
    path = "/v1/homework/counts",
    tag = "homework",
    responses(
        (status = 200, body = HomeworkCounts),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(super) async fn counts(
    State(state): State<AppState>,
    access: Permitted<HomeworkView>,
) -> Result<Json<HomeworkCounts>, AppError> {
    let ws = &access.workspace_id;
    let mut tx = TenantTx::begin(&state.pool, ws).await?;
    let conn = tx.conn();
    let today = workspace_now::today(conn, ws).await?;
    let all: Vec<(String, String, Option<String>, String)> = sqlx::query_as(
        "select id, class_id, section_id, due_on::text from homework_assignment where workspace_id = $1",
    )
    .bind(ws)
    .fetch_all(&mut *conn)
    .await?;
    let asked: Vec<Asked> = all
        .into_iter()
        .map(|(id, class_id, section_id, due_on)| Asked {
            id,
            class_id,
            section_id,
            due_on,
        })
        .collect();
    let progress = progress_of(conn, ws, &today, &asked).await?;
    let mut counts = HomeworkCounts {
        open: 0,
        missing: 0,
        late: 0,
    };
    for row in &asked {
        if row.due_on.as_str() >= today.as_str() {
            counts.open += 1;
        }
        if let Some(one) = progress.get(&row.id) {
            counts.missing += one.missing;
            counts.late += one.late;
        }
    }
    Ok(Json(counts))
}

/// The subjects the institution teaches, which work can be set in.
#[utoipa::path(
    get,
    path = "/v1/homework/subjects",
    tag = "homework",
    responses(
        (status = 200, body = HomeworkSubjectChoices),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(super) async fn subjects(
    State(state): State<AppState>,
    access: Permitted<HomeworkView>,
) -> Result<Json<HomeworkSubjectChoices>, AppError> {
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let subjects = sqlx::query_as(
        "select id, name, code from subject where workspace_id = $1 order by lower(name), id",
    )
    .bind(&access.workspace_id)
    .fetch_all(tx.conn())
    .await?;
    Ok(Json(HomeworkSubjectChoices { subjects }))
}
