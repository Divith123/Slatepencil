//! The loans list: by status, book or person, searched by title, name or number.

use axum::{Json, extract::State};
use persistence::tenant::TenantTx;
use serde::Serialize;
use utoipa::ToSchema;

use super::{
    input,
    model::{self, LOAN_SELECT, Loan, LoanRow},
};
use crate::{
    error::AppError,
    extract::access::Permitted,
    http::{Page, PageBounds, Params, like_pattern, search_text},
    shared::policies::LibraryView,
    state::AppState,
};

/// A page of loans, newest first.
#[derive(Debug, Serialize, ToSchema)]
pub struct LoanList {
    /// The loans on this page.
    pub loans: Vec<Loan>,
    /// How many match in all.
    pub total: i64,
}

const LOAN_FILTER: &str = "l.workspace_id = $1
    and ($2::text is null or l.book_id = $2)
    and ($3::text is null or l.student_id = $3)
    and ($4::text is null or l.staff_id = $4)
    and ($5::text is null
         or ($5 = 'returned' and l.returned_on is not null)
         or ($5 = 'issued' and l.returned_on is null and l.due_on >= $6::date)
         or ($5 = 'overdue' and l.returned_on is null and l.due_on < $6::date))
    and ($7::text is null
         or lower(b.title) like $7
         or lower(concat_ws(' ', s.first_name, s.last_name)) like $7
         or lower(coalesce(s.admission_number, '')) like $7
         or lower(concat_ws(' ', m.first_name, m.last_name)) like $7
         or lower(coalesce(m.employee_id, '')) like $7)";

/// Loans, by status, book or person, searched by title, name or number.
#[utoipa::path(
    get,
    path = "/v1/library/loans",
    tag = "library",
    params(
        ("q" = Option<String>, Query, description = "Part of a title, a name, an admission number or an employee ID"),
        ("status" = Option<String>, Query, description = "issued, overdue or returned"),
        ("bookId" = Option<String>, Query, description = "One book"),
        ("studentId" = Option<String>, Query, description = "One student"),
        ("staffId" = Option<String>, Query, description = "One member of staff"),
        ("limit" = Option<i64>, Query, description = "1 to 200, default 100"),
        ("offset" = Option<i64>, Query, description = "Rows to skip"),
    ),
    responses(
        (status = 200, body = LoanList),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(super) async fn list(
    State(state): State<AppState>,
    access: Permitted<LibraryView>,
    params: Params,
) -> Result<Json<LoanList>, AppError> {
    let query = input::query(&params, input::loans_query)?;
    let page = Page::read(
        params.get("limit"),
        params.get("offset"),
        PageBounds::default(),
    );
    let search = search_text(query.text("q"));
    let pattern = (!search.is_empty()).then(|| like_pattern(&search));
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let (_, _, today) = model::desk(conn, &access.workspace_id).await?;
    let rows: Vec<LoanRow> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "{LOAN_SELECT} where {LOAN_FILTER} order by l.issued_on desc, l.created_at desc, l.id limit $8 offset $9"
    )))
    .bind(&access.workspace_id)
    .bind(query.text("bookId"))
    .bind(query.text("studentId"))
    .bind(query.text("staffId"))
    .bind(query.text("status"))
    .bind(&today)
    .bind(&pattern)
    .bind(page.limit)
    .bind(page.offset)
    .fetch_all(&mut *conn)
    .await?;
    let total = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
        "select count(*) from library_loan l join library_book b on b.id = l.book_id
           left join student s on s.id = l.student_id left join staff_member m on m.id = l.staff_id
          where {LOAN_FILTER}"
    )))
    .bind(&access.workspace_id)
    .bind(query.text("bookId"))
    .bind(query.text("studentId"))
    .bind(query.text("staffId"))
    .bind(query.text("status"))
    .bind(&today)
    .bind(&pattern)
    .fetch_one(&mut *conn)
    .await?;
    let loans = rows.into_iter().map(|row| row.into_loan(&today)).collect();
    Ok(Json(LoanList { loans, total }))
}
