//! The lending desk: how the library lends, and the people a copy may go to.

use axum::{Json, extract::State};
use domain_core::names::full_name;
use persistence::tenant::TenantTx;
use serde::Serialize;
use sqlx::FromRow;
use utoipa::ToSchema;

use super::{input, model};
use crate::{
    error::AppError,
    extract::access::Permitted,
    http::{JsonBody, Params, like_pattern, search_text},
    shared::policies::{LibraryEdit, LibraryView},
    state::AppState,
};

/// Someone a copy may be lent to. Enough to choose the right person: no contact details.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct Borrower {
    /// The student or member of staff.
    pub id: String,
    /// `student` or `staff`.
    pub kind: &'static str,
    /// Their name.
    pub name: String,
    /// Admission number or employee ID, then class or designation, joined by ` · `.
    pub detail: String,
}

/// The people a search found.
#[derive(Debug, Serialize, ToSchema)]
pub struct BorrowerList {
    /// At most 50, by name.
    pub borrowers: Vec<Borrower>,
}

#[derive(FromRow)]
struct PersonRow {
    id: String,
    first_name: String,
    last_name: Option<String>,
    number: Option<String>,
    group_name: Option<String>,
}

fn detail(parts: [Option<String>; 2]) -> String {
    parts
        .into_iter()
        .flatten()
        .filter(|p| !p.is_empty())
        .collect::<Vec<_>>()
        .join(" · ")
}

/// Students or staff a copy may be lent to, found by name or number. It does not depend on the
/// right to open the student or staff register, so it returns nothing more than the desk needs.
#[utoipa::path(
    get,
    path = "/v1/library/borrowers",
    tag = "library",
    params(
        ("kind" = Option<String>, Query, description = "`staff`, or (default) students"),
        ("q" = Option<String>, Query, description = "Part of a name, an admission number or an employee ID"),
    ),
    responses(
        (status = 200, body = BorrowerList),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(super) async fn borrowers(
    State(state): State<AppState>,
    access: Permitted<LibraryEdit>,
    params: Params,
) -> Result<Json<BorrowerList>, AppError> {
    let query = input::query(&params, input::borrowers_query)?;
    let pattern = like_pattern(&search_text(query.text("q")));
    let staff = query.text("kind") == Some("staff");
    let sql = if staff {
        "select m.id, m.first_name, m.last_name, m.employee_id as number, m.designation as group_name
           from staff_member m
          where m.workspace_id = $1 and m.status <> 'left'
            and (lower(concat_ws(' ', m.first_name, m.last_name)) like $2 or lower(coalesce(m.employee_id, '')) like $2)
          order by m.first_name, m.last_name, m.id limit 50"
    } else {
        "select s.id, s.first_name, s.last_name, s.admission_number as number, c.name as group_name
           from student s left join school_class c on c.id = s.class_id
          where s.workspace_id = $1 and s.status = 'active'
            and (lower(concat_ws(' ', s.first_name, s.last_name)) like $2 or lower(coalesce(s.admission_number, '')) like $2)
          order by s.first_name, s.last_name, s.id limit 50"
    };
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let rows: Vec<PersonRow> = sqlx::query_as(sql)
        .bind(&access.workspace_id)
        .bind(&pattern)
        .fetch_all(tx.conn())
        .await?;
    let borrowers = rows
        .into_iter()
        .map(|row| Borrower {
            name: full_name(&row.first_name, row.last_name.as_deref()),
            detail: detail([row.number, row.group_name]),
            id: row.id,
            kind: if staff { "staff" } else { "student" },
        })
        .collect();
    Ok(Json(BorrowerList { borrowers }))
}

/// How this library lends: days, fine, books at once, renewals.
#[utoipa::path(
    get,
    path = "/v1/library/rules",
    tag = "library",
    responses(
        (status = 200, body = model::Rules),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(super) async fn rules(
    State(state): State<AppState>,
    access: Permitted<LibraryView>,
) -> Result<Json<model::Rules>, AppError> {
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    Ok(Json(read_rules(tx.conn(), &access.workspace_id).await?))
}

async fn read_rules(
    conn: &mut sqlx::PgConnection,
    workspace: &str,
) -> Result<model::Rules, AppError> {
    let (rules, custom, _) = model::desk(conn, workspace).await?;
    Ok(model::Rules {
        loan_days: rules.loan_days,
        fine_per_day: rules.fine_per_day,
        max_loans: rules.max_loans,
        max_renewals: rules.max_renewals,
        custom,
    })
}

/// Change how this library lends. Every rule is sent each time.
#[utoipa::path(
    patch,
    path = "/v1/library/rules",
    tag = "library",
    request_body(content = Value, description = "loanDays (1–180), finePerDay (0–1000000 minor units), maxLoans (1–50), maxRenewals (0–10)"),
    responses(
        (status = 200, body = model::Rules),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(super) async fn save_rules(
    State(state): State<AppState>,
    access: Permitted<LibraryEdit>,
    JsonBody(body): JsonBody,
) -> Result<Json<model::Rules>, AppError> {
    let checked = input::rules_body(&body)?;
    let number = |name: &str| checked.whole(name).unwrap_or_default();
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    sqlx::query(
        "insert into library_rule (workspace_id, loan_days, fine_per_day, max_loans, max_renewals)
         values ($1, $2, $3, $4, $5)
         on conflict (workspace_id) do update
            set loan_days = excluded.loan_days, fine_per_day = excluded.fine_per_day,
                max_loans = excluded.max_loans, max_renewals = excluded.max_renewals,
                updated_at = now() at time zone 'utc'",
    )
    .bind(&access.workspace_id)
    .bind(i32::try_from(number("loanDays")).unwrap_or_default())
    .bind(number("finePerDay"))
    .bind(i32::try_from(number("maxLoans")).unwrap_or_default())
    .bind(i32::try_from(number("maxRenewals")).unwrap_or_default())
    .execute(&mut *conn)
    .await?;
    let saved = read_rules(conn, &access.workspace_id).await?;
    tx.commit().await?;
    Ok(Json(saved))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_detail_joins_only_what_is_there() {
        assert_eq!(
            detail([Some("A-1".into()), Some("Grade 5".into())]),
            "A-1 · Grade 5"
        );
        assert_eq!(detail([None, Some("Librarian".into())]), "Librarian");
        assert_eq!(detail([Some(String::new()), None]), "");
    }
}
