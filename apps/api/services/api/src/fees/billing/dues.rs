//! Students who have been billed, with what each owes, searched, filtered and paged.

use axum::{Json, extract::State};
use domain_core::text::{cut_utf16, is_js_space};
use persistence::tenant::TenantTx;
use serde::Serialize;
use sqlx::FromRow;
use utoipa::ToSchema;

use crate::fees::{FeesView, payments::steps, request::dto::dues_params};
use crate::{
    error::AppError,
    extract::access::Permitted,
    http::{Page, PageBounds, Params, like_pattern},
    state::AppState,
};

/// One billed student.
#[derive(Debug, Serialize, ToSchema, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct DueRow {
    /// The student.
    pub student_id: String,
    /// Given names.
    pub first_name: String,
    /// Family name.
    pub last_name: String,
    /// Their number at the institution.
    pub admission_number: Option<String>,
    /// The class.
    pub class_id: Option<String>,
    /// The class's name.
    pub class_name: Option<String>,
    /// The section's name.
    pub section_name: Option<String>,
    /// Billed so far, after discounts.
    pub charged: i64,
    /// Received so far, voided payments excluded.
    pub paid: i64,
    /// Still owed.
    pub balance: i64,
    /// The part of what is owed that is past its date.
    pub overdue: i64,
    /// The earliest date on which something still owed falls due.
    pub next_due: Option<String>,
    /// `overdue`, `due` or `paid`.
    #[sqlx(skip)]
    pub status: String,
    /// How many students match, across all pages.
    #[serde(skip)]
    #[schema(ignore)]
    total: i64,
}

/// Billed students with what each owes.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct DueList {
    /// The institution's currency.
    pub currency: String,
    /// How many students match the filter.
    pub total: i64,
    /// This page.
    pub dues: Vec<DueRow>,
}

const ORDER_BY_NAME: &str = "lower(first_name), lower(last_name), student_id";
const ORDER_BY_DUE: &str = "next_due asc nulls last, lower(first_name), student_id";
const ORDER_BY_BALANCE: &str = "balance desc, lower(first_name), student_id";

/// Billed students with what each owes, searched, filtered and paged.
#[utoipa::path(
    get,
    path = "/v1/fees/dues",
    tag = "fees",
    params(
        ("q" = Option<String>, Query, description = "Part of a name or admission number (at most 80 characters)"),
        ("classId" = Option<String>, Query, description = "One class"),
        ("status" = Option<String>, Query, description = "due, overdue or paid"),
        ("sort" = Option<String>, Query, description = "name, balance (default) or due"),
        ("limit" = Option<i64>, Query, description = "1 to 200, default 100"),
        ("offset" = Option<i64>, Query, description = "Rows to skip"),
    ),
    responses(
        (status = 200, body = DueList),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::fees) async fn handler(
    State(state): State<AppState>,
    access: Permitted<FeesView>,
    params: Params,
) -> Result<Json<DueList>, AppError> {
    let query = dues_params(&params)?;
    let text = |name: &str| query.get(name).and_then(serde_json::Value::as_str);
    let page = Page::read(
        params.get("limit"),
        params.get("offset"),
        PageBounds::default(),
    );
    let typed = cut_utf16(text("q").unwrap_or_default().trim_matches(is_js_space), 80);
    let pattern = (!typed.is_empty()).then(|| like_pattern(&typed));
    let order = match text("sort") {
        Some("name") => ORDER_BY_NAME,
        Some("due") => ORDER_BY_DUE,
        _ => ORDER_BY_BALANCE,
    };
    let workspace = access.workspace_id.as_str();
    let mut tx = TenantTx::begin(&state.pool, workspace).await?;
    let conn = tx.conn();
    let (currency, today) = steps::settings(conn, workspace).await?;
    let mut rows: Vec<DueRow> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "with paid_by_charge as (
            select l.charge_id, sum(l.amount)::bigint as paid
              from fee_payment_line l join fee_payment p on p.id = l.payment_id
             where p.workspace_id = $1 and p.voided_at is null
             group by l.charge_id),
         per_student as (
            select s.id as student_id, s.first_name, s.last_name, s.admission_number, s.class_id,
                   c.name as class_name, sec.name as section_name,
                   sum(fc.amount - fc.discount)::bigint as charged,
                   sum(coalesce(p.paid, 0))::bigint as paid,
                   sum(fc.amount - fc.discount - coalesce(p.paid, 0))::bigint as balance,
                   sum(case when fc.due_date < $2::date then fc.amount - fc.discount - coalesce(p.paid, 0) else 0 end)::bigint as overdue,
                   min(case when fc.amount - fc.discount - coalesce(p.paid, 0) > 0 then fc.due_date end)::text as next_due
              from student s
              join fee_charge fc on fc.student_id = s.id and fc.workspace_id = s.workspace_id
              left join paid_by_charge p on p.charge_id = fc.id
              left join school_class c on c.id = s.class_id
              left join class_section sec on sec.id = s.section_id
             where s.workspace_id = $1
               and ($3::text is null or s.class_id = $3)
               and ($4::text is null or s.first_name ilike $4 or s.last_name ilike $4
                    or s.admission_number ilike $4 or (s.first_name || ' ' || s.last_name) ilike $4)
             group by s.id, c.name, sec.name)
         select *, count(*) over ()::bigint as total from per_student
          where ($5::text is null or ($5 = 'due' and balance > 0) or ($5 = 'overdue' and overdue > 0)
                 or ($5 = 'paid' and balance <= 0))
          order by {order}
          limit $6 offset $7"
    )))
    .bind(workspace)
    .bind(&today)
    .bind(text("classId"))
    .bind(&pattern)
    .bind(text("status"))
    .bind(page.limit)
    .bind(page.offset)
    .fetch_all(&mut *conn)
    .await?;
    let total = rows.first().map_or(0, |row| row.total);
    for row in &mut rows {
        row.status = String::from(if row.overdue > 0 {
            "overdue"
        } else if row.balance > 0 {
            "due"
        } else {
            "paid"
        });
    }
    Ok(Json(DueList {
        currency,
        total,
        dues: rows,
    }))
}
