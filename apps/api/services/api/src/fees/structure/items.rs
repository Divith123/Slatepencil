//! The fee structure: what each class is charged, and when. A line can cover one class, several, or
//! every student.

use api_contract::ApiError;
use axum::{Json, extract::State};
use persistence::tenant::TenantTx;
use serde::Serialize;
use sqlx::{FromRow, PgConnection};
use utoipa::ToSchema;

use crate::fees::FeesView;
use crate::{error::AppError, extract::access::Permitted, state::AppState};

/// One line of the fee structure.
#[derive(Debug, Clone, Serialize, ToSchema, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct FeeItem {
    /// The line.
    pub id: String,
    /// What it is called.
    pub name: String,
    /// The class it covers, or `null` for every student.
    pub class_id: Option<String>,
    /// The class's name, `null` when the line covers every student.
    pub class_name: Option<String>,
    /// Minor units.
    pub amount: i64,
    /// `YYYY-MM-DD`.
    pub due_date: String,
    /// How many students have been charged from this line so far.
    pub charged: i64,
}

/// The lines of the fee structure.
#[derive(Debug, Serialize, ToSchema)]
pub struct FeeItemList {
    /// Lines for every student first, then by class.
    pub items: Vec<FeeItem>,
}

/// One line, wrapped as the legacy API wrapped it.
#[derive(Debug, Serialize, ToSchema)]
pub struct FeeItemEnvelope {
    /// The line.
    pub item: FeeItem,
}

/// The columns of a [`FeeItem`], for a select from `fee_item i left join school_class c`.
pub(in crate::fees) const COLUMNS: &str =
    "i.id, i.name, i.class_id, c.name as class_name, i.amount, i.due_date::text as due_date,
    (select count(*) from fee_charge fc where fc.fee_item_id = i.id)::bigint as charged";

/// A line of this institution's fee structure, or the 404.
pub(in crate::fees) async fn read_item(
    conn: &mut PgConnection,
    workspace_id: &str,
    id: &str,
) -> Result<FeeItem, AppError> {
    let row: Option<FeeItem> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select {COLUMNS} from fee_item i left join school_class c on c.id = i.class_id
          where i.id = $1 and i.workspace_id = $2"
    )))
    .bind(id)
    .bind(workspace_id)
    .fetch_optional(conn)
    .await?;
    row.ok_or_else(|| ApiError::not_found("That fee was not found.").into())
}

/// The fee structure: what each class is charged, and when.
#[utoipa::path(
    get,
    path = "/v1/fees/items",
    tag = "fees",
    responses(
        (status = 200, body = FeeItemList),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::fees) async fn list(
    State(state): State<AppState>,
    access: Permitted<FeesView>,
) -> Result<Json<FeeItemList>, AppError> {
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let items: Vec<FeeItem> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select {COLUMNS} from fee_item i left join school_class c on c.id = i.class_id
          where i.workspace_id = $1
          order by (i.class_id is not null), c.position, lower(c.name), i.due_date, lower(i.name), i.id"
    )))
    .bind(&access.workspace_id)
    .fetch_all(tx.conn())
    .await?;
    Ok(Json(FeeItemList { items }))
}
