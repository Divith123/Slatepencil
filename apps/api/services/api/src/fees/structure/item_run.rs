//! Charging the students a line of the fee structure covers.

use axum::{
    Json,
    extract::{Path, State},
};
use persistence::tenant::TenantTx;
use serde::Serialize;
use serde_json::Value;
use utoipa::ToSchema;

use crate::fees::{FeesEdit, structure::items::read_item};
use crate::{
    error::AppError,
    extract::access::Permitted,
    http::{JsonBody, record_id},
    scholarships::awarding::application::sync_students,
    state::AppState,
};

/// What charging a line did.
#[derive(Debug, Serialize, ToSchema)]
pub struct ChargeRun {
    /// Students the line covers.
    pub students: i64,
    /// Students charged now (or that would be, on a dry run).
    pub charged: i64,
    /// Students who already had this charge.
    pub skipped: i64,
}

/// The students a line covers: those here now, in its class when it has one. A graduate is not
/// charged for next year.
const COVERED: &str =
    "s.workspace_id = $1 and s.status = 'active' and ($2::text is null or s.class_id = $2)";

/// Charge the students a line covers who have not been charged from it yet, or count them first with
/// `dryRun`. Running it again later picks up students who joined since.
#[utoipa::path(
    post,
    path = "/v1/fees/items/{id}/charge",
    tag = "fees",
    params(("id" = String, Path, description = "The line")),
    request_body(content = Value, description = "dryRun?: count the students without charging them"),
    responses(
        (status = 200, body = ChargeRun),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::fees) async fn handler(
    State(state): State<AppState>,
    access: Permitted<FeesEdit>,
    Path(id): Path<String>,
    JsonBody(body): JsonBody,
) -> Result<Json<ChargeRun>, AppError> {
    record_id(&id)?;
    let kept = crate::fees::request::dto::charge_run_body(&body)?;
    let dry_run = kept.get("dryRun") == Some(&Value::Bool(true));
    let workspace = access.workspace_id.as_str();
    let mut tx = TenantTx::begin(&state.pool, workspace).await?;
    let conn = tx.conn();
    let item = read_item(conn, workspace, &id).await?;

    let students: i64 = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
        "select count(*) from student s where {COVERED}"
    )))
    .bind(workspace)
    .bind(&item.class_id)
    .fetch_one(&mut *conn)
    .await?;
    let waiting: Vec<String> = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
        "select s.id from student s
          where {COVERED}
            and not exists (select 1 from fee_charge c where c.fee_item_id = $3 and c.student_id = s.id)
          order by s.id"
    )))
    .bind(workspace)
    .bind(&item.class_id)
    .bind(&id)
    .fetch_all(&mut *conn)
    .await?;

    let mut charged = i64::try_from(waiting.len()).unwrap_or(i64::MAX);
    if !dry_run && !waiting.is_empty() {
        let created = sqlx::query(
            "insert into fee_charge (id, workspace_id, student_id, fee_item_id, name, amount, due_date, created_at, updated_at)
             select gen_random_uuid()::text, $1, s, $2, $3, $4, $5::date, now() at time zone 'utc', now() at time zone 'utc'
               from unnest($6::text[]) as s
             on conflict do nothing",
        )
        .bind(workspace)
        .bind(&id)
        .bind(&item.name)
        .bind(item.amount)
        .bind(&item.due_date)
        .bind(&waiting)
        .execute(&mut *conn)
        .await?;
        charged = i64::try_from(created.rows_affected()).unwrap_or(i64::MAX);
        sync_students(conn, workspace, &waiting).await?;
        crate::ledger::charges_changed(conn, &access, crate::ledger::Scope::Students(&waiting))
            .await?;
        tx.commit().await?;
    }
    Ok(Json(ChargeRun {
        students,
        charged,
        skipped: students - charged,
    }))
}
