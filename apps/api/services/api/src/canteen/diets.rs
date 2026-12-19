//! The diet on record for each student: what they must not eat and what they follow. Every sale is
//! checked against it.

use axum::{
    Json,
    extract::{Path, State},
};
use domain_campus::canteen::{ALLERGENS, CANTEEN_LIMITS, DIETS, tidy_list};
use domain_core::names::full_name;
use persistence::tenant::TenantTx;
use serde::Serialize;
use sqlx::FromRow;
use utoipa::ToSchema;
use uuid::Uuid;

use super::{
    audit::events::log_event,
    model::{ISO, find_student},
    policy::{DietsEdit, DietsView},
    request::input,
    request::menu_input,
};
use crate::{
    error::AppError,
    extract::access::{Access, Permitted},
    http::{JsonBody, Page, PageBounds, Params, like_pattern, record_id, search_text},
    shared::workspace_now,
    state::AppState,
};

/// What a student must avoid and the diets they follow.
#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct DietRecord {
    /// The student.
    pub student_id: String,
    /// Their name.
    pub name: String,
    /// Their admission number.
    pub admission_number: String,
    /// Their class.
    pub class_name: String,
    /// What they must not eat.
    pub allergens: Vec<String>,
    /// The diets they follow.
    pub diets: Vec<String>,
    /// A note, which the canteen's log never repeats.
    pub note: String,
    /// When the record was last set.
    pub updated_at: Option<String>,
    /// Who set it.
    pub updated_by_name: String,
}

/// A page of diet records.
#[derive(Debug, Serialize, ToSchema)]
pub struct DietRecordList {
    /// Students with a record, or the ones a search found.
    pub diets: Vec<DietRecord>,
    /// How many match in all.
    pub total: i64,
}

#[derive(FromRow)]
struct Row {
    student_id: String,
    first_name: String,
    last_name: String,
    admission_number: Option<String>,
    class_name: Option<String>,
    allergens: Option<Vec<String>>,
    diets: Option<Vec<String>>,
    note: Option<String>,
    updated_at: Option<String>,
    updated_by_name: Option<String>,
}

impl From<Row> for DietRecord {
    fn from(row: Row) -> Self {
        Self {
            name: full_name(&row.first_name, Some(&row.last_name)),
            admission_number: row.admission_number.unwrap_or_default(),
            class_name: row.class_name.unwrap_or_default(),
            allergens: row.allergens.unwrap_or_default(),
            diets: row.diets.unwrap_or_default(),
            note: row.note.unwrap_or_default(),
            updated_at: row.updated_at,
            updated_by_name: row.updated_by_name.unwrap_or_default(),
            student_id: row.student_id,
        }
    }
}

fn select() -> String {
    format!(
        "select s.id as student_id, s.first_name, s.last_name, s.admission_number, c.name as class_name,
                d.allergens, d.diets, d.note, to_char(d.updated_at, {ISO}) as updated_at,
                d.actor_name as updated_by_name
           from student s
           left join school_class c on c.id = s.class_id
           left join canteen_diet d on d.student_id = s.id and d.workspace_id = s.workspace_id"
    )
}

const FILTER: &str = "s.workspace_id = $1 and s.status = 'active'
    and ($2::text is null or lower(concat_ws(' ', s.first_name, s.last_name)) like $2
         or lower(coalesce(s.admission_number, '')) like $2)
    and ($3 or d.id is not null)";

/// Students who have a diet on record or, when searched for, any student, so a record can be made
/// for someone who has none. A search needs a few letters, so the register cannot be browsed.
#[utoipa::path(
    get,
    path = "/v1/diets",
    tag = "canteen",
    params(
        ("q" = Option<String>, Query, description = "Part of a name or admission number: at least 2 letters finds any student"),
        ("limit" = Option<i64>, Query, description = "1 to 200, default 100 (a search answers with at most 8)"),
        ("offset" = Option<i64>, Query, description = "Rows to skip"),
    ),
    responses(
        (status = 200, body = DietRecordList),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(super) async fn list(
    State(state): State<AppState>,
    access: Permitted<DietsView>,
    params: Params,
) -> Result<Json<DietRecordList>, AppError> {
    let query = input::query(&params, menu_input::diets_query)?;
    let page = Page::read(
        params.get("limit"),
        params.get("offset"),
        PageBounds::default(),
    );
    let text = search_text(query.text("q"));
    let searching = text.encode_utf16().count() >= CANTEEN_LIMITS.lookup_min;
    let pattern = searching.then(|| like_pattern(&text));
    let (limit, offset) = if searching {
        (CANTEEN_LIMITS.lookup_max, 0)
    } else {
        (page.limit, page.offset)
    };
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let rows: Vec<Row> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "{} where {FILTER} order by s.first_name, s.last_name, s.id limit $4 offset $5",
        select()
    )))
    .bind(&access.workspace_id)
    .bind(&pattern)
    .bind(searching)
    .bind(limit)
    .bind(offset)
    .fetch_all(&mut *conn)
    .await?;
    let total = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
        "select count(*) from student s
           left join canteen_diet d on d.student_id = s.id and d.workspace_id = s.workspace_id
          where {FILTER}"
    )))
    .bind(&access.workspace_id)
    .bind(&pattern)
    .bind(searching)
    .fetch_one(conn)
    .await?;
    Ok(Json(DietRecordList {
        diets: rows.into_iter().map(DietRecord::from).collect(),
        total,
    }))
}

fn count_new(next: &[String], previous: &[String]) -> usize {
    next.iter().filter(|one| !previous.contains(one)).count()
}

/// Replaces a student's record with what was sent; a record with nothing in it is removed.
async fn write_record(
    conn: &mut sqlx::PgConnection,
    access: &Access,
    student_id: &str,
    (allergens, diets, note): (&[String], &[String], &str),
) -> Result<(), sqlx::Error> {
    if allergens.is_empty() && diets.is_empty() && note.is_empty() {
        sqlx::query("delete from canteen_diet where workspace_id = $1 and student_id = $2")
            .bind(&access.workspace_id)
            .bind(student_id)
            .execute(conn)
            .await?;
        return Ok(());
    }
    sqlx::query(
        "insert into canteen_diet (id, workspace_id, student_id, allergens, diets, note, actor_id, actor_name)
         values ($1, $2, $3, $4, $5, $6, $7, $8)
         on conflict (workspace_id, student_id) do update
            set allergens = excluded.allergens, diets = excluded.diets, note = excluded.note,
                actor_id = excluded.actor_id, actor_name = excluded.actor_name,
                updated_at = now() at time zone 'utc'",
    )
    .bind(Uuid::new_v4().to_string())
    .bind(&access.workspace_id)
    .bind(student_id)
    .bind(allergens)
    .bind(diets)
    .bind(note)
    .bind(&access.user.id)
    .bind(&access.user.name)
    .execute(conn)
    .await?;
    Ok(())
}

/// Set what a student must avoid and what they follow, replacing what was there. A record with
/// nothing in it is removed.
///
/// The change is logged with who made it and how many things were added and taken away, but not
/// which, so the log can be read by people who handle money and not health.
#[utoipa::path(
    put,
    path = "/v1/diets/{studentId}",
    tag = "canteen",
    params(("studentId" = String, Path, description = "The student")),
    request_body(content = Value, description = "allergens, diets; note?"),
    responses(
        (status = 200, body = DietRecord),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, description = "No such student on the register", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(super) async fn save(
    State(state): State<AppState>,
    access: Permitted<DietsEdit>,
    Path(student_id): Path<String>,
    JsonBody(body): JsonBody,
) -> Result<Json<DietRecord>, AppError> {
    record_id(&student_id)?;
    let kept = menu_input::diet_body(&body)?;
    let allergens = tidy_list(&ALLERGENS, &kept.strings("allergens"));
    let diets = tidy_list(&DIETS, &kept.strings("diets"));
    let note = kept.text("note").unwrap_or_default();
    let workspace = access.workspace_id.as_str();
    let mut tx = TenantTx::begin(&state.pool, workspace).await?;
    let conn = tx.conn();
    let student = find_student(conn, workspace, &student_id).await?;
    let day = workspace_now::today(conn, workspace).await?;
    let before: Option<(Vec<String>, Vec<String>, String)> = sqlx::query_as(
        "select allergens, diets, note from canteen_diet
          where workspace_id = $1 and student_id = $2 for update",
    )
    .bind(workspace)
    .bind(&student.id)
    .fetch_optional(&mut *conn)
    .await?;
    write_record(conn, &access, &student.id, (&allergens, &diets, note)).await?;
    let (was_allergens, was_diets, was_note) = before.unwrap_or_default();
    let added = count_new(&allergens, &was_allergens) + count_new(&diets, &was_diets);
    let removed = count_new(&was_allergens, &allergens) + count_new(&was_diets, &diets);
    if added > 0 || removed > 0 || was_note != note {
        log_event(
            conn,
            &access,
            &day,
            "diet.changed",
            &format!(
                "The diet record of {} was changed: {added} added, {removed} taken away.",
                student.name
            ),
            Some(&student.id),
        )
        .await?;
    }
    let after: Row = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "{} where s.workspace_id = $1 and s.id = $2",
        select()
    )))
    .bind(workspace)
    .bind(&student.id)
    .fetch_one(&mut *conn)
    .await?;
    tx.commit().await?;
    Ok(Json(DietRecord::from(after)))
}
