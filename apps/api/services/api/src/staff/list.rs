//! The register: staff searched, filtered, ordered and paged, and one staff member.

use axum::{
    Json,
    extract::{Path, State},
};
use persistence::tenant::TenantTx;
use sqlx::FromRow;

use super::{
    input,
    model::{
        COLUMNS, StaffEnvelope, StaffList, StaffMember, StaffRecord, access_by_email, access_for,
        get,
    },
    policy::StaffView,
};
use crate::{
    error::AppError,
    extract::access::Permitted,
    http::{Page, PageBounds, Params, like_pattern, record_id},
    state::AppState,
};

const CATEGORIES: [&str; 3] = ["teaching", "administrative", "support"];
const STATUSES: [&str; 3] = ["active", "on-leave", "left"];
const KEYS: [&str; 10] = [
    "name",
    "employee",
    "category",
    "designation",
    "department",
    "status",
    "joined",
    "phone",
    "email",
    "recent",
];

/// The words of a comma-separated filter that are real values, in the order the values are listed.
fn pick(allowed: &[&'static str], raw: Option<&str>) -> Vec<&'static str> {
    let wanted: Vec<&str> = raw.unwrap_or_default().split(',').map(str::trim).collect();
    allowed
        .iter()
        .copied()
        .filter(|v| wanted.contains(v))
        .collect()
}

/// `name`, `-joined` and the like; anything else is A to Z. `recent` has always meant newest first.
fn read_ordering(raw: Option<&str>) -> (&'static str, bool) {
    let raw = raw.unwrap_or_default();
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

/// Empty values go last whichever way a list runs.
fn ordered(expr: &str, descending: bool) -> String {
    format!(
        "{expr} {} nulls last",
        if descending { "desc" } else { "asc" }
    )
}

/// The ORDER BY, ending in the id so a page never repeats or skips a row.
fn order_by(key: &str, descending: bool) -> String {
    let name = [
        ordered("lower(first_name)", descending),
        ordered("lower(last_name)", descending),
    ];
    let lead = match key {
        "employee" => Some(ordered("lower(employee_id)", descending)),
        "category" => Some(ordered(
            "case category when 'teaching' then 1 when 'administrative' then 2 else 3 end",
            descending,
        )),
        "designation" => Some(ordered("nullif(lower(designation), '')", descending)),
        "department" => Some(ordered("nullif(lower(department), '')", descending)),
        "status" => Some(ordered(
            "case status when 'active' then 1 when 'on-leave' then 2 else 3 end",
            descending,
        )),
        "joined" => Some(ordered("joined_on", descending)),
        "phone" => Some(ordered("nullif(phone, '')", descending)),
        "email" => Some(ordered("nullif(lower(email), '')", descending)),
        "recent" => {
            return format!(
                "created_at {}, id asc",
                if descending { "desc" } else { "asc" }
            );
        }
        _ => None,
    };
    let parts: Vec<String> = lead.into_iter().chain(name).collect();
    format!("{}, id asc", parts.join(", "))
}

#[derive(FromRow)]
struct Counted {
    count: i64,
}

/// Staff, searched, filtered, sorted and paged.
#[utoipa::path(
    get,
    path = "/v1/staff",
    tag = "staff",
    params(
        ("q" = Option<String>, Query, description = "Part of a name, employee ID, designation, department, email or phone"),
        ("category" = Option<String>, Query, description = "teaching, administrative or support; several separated by commas"),
        ("status" = Option<String>, Query, description = "active, on-leave or left; several separated by commas"),
        ("sort" = Option<String>, Query, description = "name, employee, category, designation, department, status, joined, phone, email or recent; `-` reverses"),
        ("limit" = Option<i64>, Query, description = "1 to 200, default 100"),
        ("offset" = Option<i64>, Query, description = "Rows to skip"),
    ),
    responses(
        (status = 200, body = StaffList),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(super) async fn list(
    State(state): State<AppState>,
    access: Permitted<StaffView>,
    params: Params,
) -> Result<Json<StaffList>, AppError> {
    let query = input::list_query(&params)?;
    let page = Page::read(
        params.get("limit"),
        params.get("offset"),
        PageBounds::default(),
    );
    let typed: String = query
        .text("q")
        .unwrap_or_default()
        .trim()
        .chars()
        .take(80)
        .collect();
    let (key, descending) = read_ordering(query.text("sort"));
    let categories = pick(&CATEGORIES, query.text("category"));
    let statuses = pick(&STATUSES, query.text("status"));
    let pattern = (!typed.is_empty()).then(|| like_pattern(&typed));
    let filter = "workspace_id = $1
        and ($2::text is null or first_name ilike $2 or last_name ilike $2 or employee_id ilike $2
             or designation ilike $2 or department ilike $2 or email ilike $2 or phone ilike $2
             or (first_name || ' ' || last_name) ilike $2)
        and (cardinality($3::text[]) = 0 or category = any($3))
        and (cardinality($4::text[]) = 0 or status = any($4))";
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let records: Vec<StaffRecord> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select {COLUMNS} from staff_member where {filter} order by {} limit $5 offset $6",
        order_by(key, descending)
    )))
    .bind(&access.workspace_id)
    .bind(&pattern)
    .bind(&categories)
    .bind(&statuses)
    .bind(page.limit)
    .bind(page.offset)
    .fetch_all(&mut *conn)
    .await?;
    let counted: Counted = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select count(*) as count from staff_member where {filter}"
    )))
    .bind(&access.workspace_id)
    .bind(&pattern)
    .bind(&categories)
    .bind(&statuses)
    .fetch_one(&mut *conn)
    .await?;
    let emails: Vec<String> = records.iter().map(|r| r.email.clone()).collect();
    let reach = access_by_email(conn, &access.workspace_id, &emails).await?;
    let staff = records
        .into_iter()
        .map(|record| StaffMember {
            access: access_for(&reach, &record.email),
            record,
        })
        .collect();
    Ok(Json(StaffList {
        staff,
        total: counted.count,
    }))
}

/// One staff member and whether they can sign in.
#[utoipa::path(
    get,
    path = "/v1/staff/{id}",
    tag = "staff",
    params(("id" = String, Path, description = "The staff member")),
    responses(
        (status = 200, body = StaffEnvelope),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(super) async fn one(
    State(state): State<AppState>,
    access: Permitted<StaffView>,
    Path(id): Path<String>,
) -> Result<Json<StaffEnvelope>, AppError> {
    record_id(&id)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let staff = get(tx.conn(), &access.workspace_id, &id).await?;
    Ok(Json(StaffEnvelope { staff }))
}
