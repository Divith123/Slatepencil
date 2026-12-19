//! The register: students searched, filtered, ordered and paged.

use std::fmt::Write as _;

use axum::{
    Json,
    extract::{Path, State},
};
use persistence::tenant::TenantTx;
use serde::Serialize;
use utoipa::ToSchema;

use super::model::{self, JOINS, SUMMARY, Student, StudentSummary};
use crate::{
    error::AppError,
    extract::access::Permitted,
    http::{Page, PageBounds, Params, like_pattern, record_id},
    shared::policies::StudentsView,
    state::AppState,
};

/// A page of the register.
#[derive(Debug, Serialize, ToSchema)]
pub struct StudentList {
    /// The students on this page.
    pub students: Vec<StudentSummary>,
    /// How many match in all.
    pub total: i64,
}

/// One student with their guardians and history.
#[derive(Debug, Serialize, ToSchema)]
pub struct StudentEnvelope {
    /// The student.
    pub student: Student,
}

/// How the register can be ordered; anything else is A to Z.
const KEYS: [&str; 9] = [
    "name",
    "admission",
    "class",
    "section",
    "gender",
    "dob",
    "guardian",
    "phone",
    "recent",
];

const LEAD_NAME: &str = "(select g.name from guardian g where g.student_id = s.id order by g.is_primary desc, g.created_at asc, g.id limit 1)";
const LEAD_PHONE: &str = "nullif((select g.phone from guardian g where g.student_id = s.id order by g.is_primary desc, g.created_at asc, g.id limit 1), '')";

fn ordered(expr: &str, descending: bool) -> String {
    format!(
        "{expr} {} nulls last",
        if descending { "desc" } else { "asc" }
    )
}

/// `name`, `-dob` and the like; `recent` has always meant newest first.
fn read_ordering(raw: Option<&str>) -> (&'static str, bool) {
    let raw = raw.unwrap_or("");
    let descending = raw.starts_with('-');
    let word = raw.strip_prefix('-').unwrap_or(raw);
    KEYS.iter()
        .find(|k| **k == word)
        .map_or(("name", false), |key| {
            (
                *key,
                if *key == "recent" {
                    !descending
                } else {
                    descending
                },
            )
        })
}

/// The ORDER BY, ending in the id so a page never repeats or skips a row.
fn order_by(key: &str, descending: bool) -> String {
    let full = [
        ordered("lower(s.first_name)", descending),
        ordered("lower(s.last_name)", descending),
    ];
    let parts: Vec<String> = match key {
        "admission" => vec![
            ordered(
                "lower(substring(s.admission_number from '^[^0-9]*'))",
                descending,
            ),
            ordered(
                "nullif(substring(s.admission_number from '[0-9]+'), '')::numeric",
                descending,
            ),
            ordered("lower(s.admission_number)", descending),
            full[0].clone(),
            full[1].clone(),
        ],
        "class" => vec![
            ordered("c.position", descending),
            ordered("lower(c.name)", descending),
            ordered("lower(sec.name)", descending),
            full[0].clone(),
            full[1].clone(),
        ],
        "section" => vec![
            ordered("lower(sec.name)", descending),
            full[0].clone(),
            full[1].clone(),
        ],
        "gender" => vec![
            ordered("s.gender", descending),
            full[0].clone(),
            full[1].clone(),
        ],
        "dob" => vec![
            ordered("s.date_of_birth", descending),
            full[0].clone(),
            full[1].clone(),
        ],
        "guardian" => vec![
            ordered(&format!("lower({LEAD_NAME})"), descending),
            full[0].clone(),
            full[1].clone(),
        ],
        "phone" => vec![
            ordered(LEAD_PHONE, descending),
            full[0].clone(),
            full[1].clone(),
        ],
        "recent" => vec![format!(
            "s.created_at {}",
            if descending { "desc" } else { "asc" }
        )],
        _ => full.to_vec(),
    };
    format!("{}, s.id asc", parts.join(", "))
}

/// Search the register.
#[utoipa::path(
    get,
    path = "/v1/students",
    tag = "students",
    params(
        ("q" = Option<String>, Query, description = "Part of a name or admission number"),
        ("classId" = Option<String>, Query, description = "One class, or `none` for students without one"),
        ("status" = Option<String>, Query, description = "`former`, `all`, or (default) current students"),
        ("sort" = Option<String>, Query, description = "name, admission, class, section, gender, dob, guardian, phone or recent; `-` reverses"),
        ("limit" = Option<i64>, Query, description = "1 to 200, default 100"),
        ("offset" = Option<i64>, Query, description = "Rows to skip"),
    ),
    responses(
        (status = 200, body = StudentList),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(super) async fn list(
    State(state): State<AppState>,
    access: Permitted<StudentsView>,
    params: Params,
) -> Result<Json<StudentList>, AppError> {
    let page = Page::validated(&params, PageBounds::default())?;
    let typed: String = params
        .get("q")
        .unwrap_or("")
        .trim()
        .chars()
        .take(80)
        .collect();
    if params
        .get("q")
        .is_some_and(|q| q.trim().chars().count() > 80)
    {
        return Err(api_contract::ApiError::invalid("Search for at most 80 characters.").into());
    }
    let (key, descending) = read_ordering(params.get("sort"));

    let mut filter = String::from("s.workspace_id = $1");
    let mut binds: Vec<String> = Vec::new();
    match params.get("status") {
        Some("former") => filter.push_str(" and s.status = 'former'"),
        Some("all") => {}
        _ => filter.push_str(" and s.status = 'active'"),
    }
    if !typed.is_empty() {
        binds.push(like_pattern(&typed));
        let n = binds.len() + 1;
        let _ = write!(
            filter,
            " and (s.first_name ilike ${n} or s.last_name ilike ${n} or s.admission_number ilike ${n} or (s.first_name || ' ' || s.last_name) ilike ${n})"
        );
    }
    match params.get("classId") {
        Some("none") => filter.push_str(" and s.class_id is null"),
        Some(id) if !id.is_empty() => {
            binds.push(id.to_owned());
            let _ = write!(filter, " and s.class_id = ${}", binds.len() + 1);
        }
        _ => {}
    }

    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let list_sql = format!(
        "select {SUMMARY} {JOINS} where {filter} order by {} limit ${} offset ${}",
        order_by(key, descending),
        binds.len() + 2,
        binds.len() + 3
    );
    let mut rows = sqlx::query_as::<_, StudentSummary>(sqlx::AssertSqlSafe(list_sql))
        .bind(&access.workspace_id);
    for b in &binds {
        rows = rows.bind(b);
    }
    let students = rows
        .bind(page.limit)
        .bind(page.offset)
        .fetch_all(&mut *conn)
        .await?;
    let count_sql = format!("select count(*) from student s where {filter}");
    let mut count =
        sqlx::query_scalar::<_, i64>(sqlx::AssertSqlSafe(count_sql)).bind(&access.workspace_id);
    for b in &binds {
        count = count.bind(b);
    }
    let total = count.fetch_one(&mut *conn).await?;
    Ok(Json(StudentList { students, total }))
}

/// One student with their guardians and history.
#[utoipa::path(
    get,
    path = "/v1/students/{id}",
    tag = "students",
    params(("id" = String, Path, description = "The student")),
    responses(
        (status = 200, body = StudentEnvelope),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(super) async fn one(
    State(state): State<AppState>,
    access: Permitted<StudentsView>,
    Path(id): Path<String>,
) -> Result<Json<StudentEnvelope>, AppError> {
    record_id(&id)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let student = model::get(tx.conn(), &access.workspace_id, &id).await?;
    Ok(Json(StudentEnvelope { student }))
}
