//! Copies with people: lent, extended and taken back, with a late fine on the student's ledger.

use api_contract::ApiError;
use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use domain_campus::library::{
    LibraryRules, fine_charge_name, holding_limit, late_fine, renewal_refused,
};
use domain_core::text::escape_braces;
use persistence::tenant::TenantTx;
use sqlx::PgConnection;
use uuid::Uuid;

use super::{
    input,
    model::{self, Loan, book_missing, loan_missing},
};
use crate::{
    error::AppError,
    extract::access::{Access, Permitted},
    http::{JsonBody, record_id},
    shared::policies::LibraryEdit,
    state::AppState,
};

/// Who a copy goes to: exactly one of a student still enrolled or a member of staff still working.
enum Borrower {
    Student(String),
    Staff(String),
}

impl Borrower {
    fn id(&self) -> &str {
        match self {
            Self::Student(id) | Self::Staff(id) => id,
        }
    }

    fn column(&self) -> &'static str {
        match self {
            Self::Student(_) => "student_id",
            Self::Staff(_) => "staff_id",
        }
    }
}

async fn borrower(
    conn: &mut PgConnection,
    workspace: &str,
    student: &str,
    staff: &str,
) -> Result<Borrower, AppError> {
    if student.is_empty() == staff.is_empty() {
        return Err(ApiError::invalid("Choose one person to lend to.").into());
    }
    if !student.is_empty() {
        let status: Option<String> =
            sqlx::query_scalar("select status from student where workspace_id = $1 and id = $2")
                .bind(workspace)
                .bind(student)
                .fetch_optional(&mut *conn)
                .await?;
        return match status.as_deref() {
            None => Err(ApiError::not_found("That person is not on the register.").into()),
            Some("active") => Ok(Borrower::Student(student.to_owned())),
            Some(_) => Err(ApiError::conflict("borrower-left", "They have left.").into()),
        };
    }
    let status: Option<String> =
        sqlx::query_scalar("select status from staff_member where workspace_id = $1 and id = $2")
            .bind(workspace)
            .bind(staff)
            .fetch_optional(&mut *conn)
            .await?;
    match status.as_deref() {
        None => Err(ApiError::not_found("That person is not on the staff list.").into()),
        Some("left") => {
            Err(ApiError::conflict("borrower-left", "They no longer work here.").into())
        }
        Some(_) => Ok(Borrower::Staff(staff.to_owned())),
    }
}

/// Takes a copy off the shelf for `who` and writes the loan; returns its id.
async fn lend(
    conn: &mut PgConnection,
    access: &Access,
    book_id: &str,
    title: &str,
    who: &Borrower,
    rules: &LibraryRules,
    today: &str,
) -> Result<String, AppError> {
    let held: bool = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
        "select exists (select 1 from library_loan where {} = $1 and book_id = $2 and returned_on is null)",
        who.column()
    )))
    .bind(who.id())
    .bind(book_id)
    .fetch_one(&mut *conn)
    .await?;
    if held {
        return Err(ApiError::conflict(
            "already-borrowed",
            format!("They already have a copy of {}.", escape_braces(title)),
        )
        .into());
    }
    // One desk at a time per borrower, so two loans at once cannot both pass the ceiling.
    sqlx::query("select pg_advisory_xact_lock(hashtext($1))")
        .bind(format!("library:{}:{}", access.workspace_id, who.id()))
        .execute(&mut *conn)
        .await?;
    let open: i64 = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
        "select count(*) from library_loan where {} = $1 and returned_on is null",
        who.column()
    )))
    .bind(who.id())
    .fetch_one(&mut *conn)
    .await?;
    if open >= i64::from(rules.max_loans) {
        return Err(ApiError::conflict("loan-limit", holding_limit(rules.max_loans)).into());
    }
    // One conditional update, so two desks lending the last copy at once cannot both succeed.
    let taken = sqlx::query(
        "update library_book set copies_available = copies_available - 1 where id = $1 and copies_available > 0",
    )
    .bind(book_id)
    .execute(&mut *conn)
    .await?;
    if taken.rows_affected() == 0 {
        return Err(ApiError::conflict(
            "copies-out",
            format!("Every copy of {} is out.", escape_braces(title)),
        )
        .into());
    }
    let id = Uuid::new_v4().to_string();
    let (student, staff) = match who {
        Borrower::Student(id) => (Some(id.as_str()), None),
        Borrower::Staff(id) => (None, Some(id.as_str())),
    };
    sqlx::query(
        "insert into library_loan (id, workspace_id, book_id, student_id, staff_id, issued_on, due_on)
         values ($1, $2, $3, $4, $5, $6::date, $6::date + $7)",
    )
    .bind(&id)
    .bind(&access.workspace_id)
    .bind(book_id)
    .bind(student)
    .bind(staff)
    .bind(today)
    .bind(rules.loan_days)
    .execute(conn)
    .await?;
    Ok(id)
}

/// Lend a copy to a student or a member of staff, within the books the library lends at once.
#[utoipa::path(
    post,
    path = "/v1/library/loans",
    tag = "library",
    request_body(content = Value, description = "bookId and one of studentId, staffId"),
    responses(
        (status = 201, body = Loan),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "Every copy is out, they hold one already or the most they may, or they have left", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(super) async fn issue(
    State(state): State<AppState>,
    access: Permitted<LibraryEdit>,
    JsonBody(body): JsonBody,
) -> Result<(StatusCode, Json<Loan>), AppError> {
    let checked = input::issue_body(&body)?;
    let text = |name: &str| {
        checked
            .text(name)
            .unwrap_or_default()
            .trim_matches(domain_core::text::is_js_space)
            .to_owned()
    };
    let book_id = text("bookId");
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let title: String =
        sqlx::query_scalar("select title from library_book where workspace_id = $1 and id = $2")
            .bind(&access.workspace_id)
            .bind(&book_id)
            .fetch_optional(&mut *conn)
            .await?
            .ok_or_else(book_missing)?;
    let who = borrower(
        conn,
        &access.workspace_id,
        &text("studentId"),
        &text("staffId"),
    )
    .await?;
    let (rules, _, today) = model::desk(conn, &access.workspace_id).await?;
    let id = lend(conn, &access, &book_id, &title, &who, &rules, &today).await?;
    let loan = model::loan(conn, &access.workspace_id, &id, &today).await?;
    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(loan)))
}

#[derive(sqlx::FromRow)]
struct OpenLoan {
    book_id: String,
    student_id: Option<String>,
    title: String,
    due_on: String,
    returned: bool,
    renewals: i32,
}

/// The loan, held for this request.
async fn held_loan(
    conn: &mut PgConnection,
    access: &Access,
    id: &str,
) -> Result<OpenLoan, AppError> {
    sqlx::query("select 1 from library_loan where workspace_id = $1 and id = $2 for update")
        .bind(&access.workspace_id)
        .bind(id)
        .fetch_optional(&mut *conn)
        .await?
        .ok_or_else(loan_missing)?;
    let loan: OpenLoan = sqlx::query_as(
        "select l.book_id, l.student_id, b.title, l.due_on::text as due_on, l.returned_on is not null as returned, l.renewals
           from library_loan l join library_book b on b.id = l.book_id where l.id = $1",
    )
    .bind(id)
    .fetch_one(conn)
    .await?;
    if loan.returned {
        return Err(
            ApiError::conflict("already-returned", "That copy has already come back.").into(),
        );
    }
    Ok(loan)
}

/// Extend a loan from its due date, within the renewals the library allows. A late copy goes back
/// first.
#[utoipa::path(
    post,
    path = "/v1/library/loans/{id}/renew",
    tag = "library",
    params(("id" = String, Path, description = "The loan")),
    responses(
        (status = 200, body = Loan),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "Back already, late, or renewed as often as allowed", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(super) async fn renew(
    State(state): State<AppState>,
    access: Permitted<LibraryEdit>,
    Path(id): Path<String>,
) -> Result<Json<Loan>, AppError> {
    record_id(&id)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let (rules, _, today) = model::desk(conn, &access.workspace_id).await?;
    let loan = held_loan(conn, &access, &id).await?;
    if loan.due_on < today {
        return Err(ApiError::conflict("loan-late", "It is late. Take it back first.").into());
    }
    if let Some(sentence) = renewal_refused(&rules, loan.renewals) {
        return Err(ApiError::conflict("renewal-limit", sentence).into());
    }
    sqlx::query(
        "update library_loan set due_on = due_on + $2, renewals = renewals + 1, updated_at = now() at time zone 'utc'
          where id = $1",
    )
    .bind(&id)
    .bind(rules.loan_days)
    .execute(&mut *conn)
    .await?;
    let renewed = model::loan(conn, &access.workspace_id, &id, &today).await?;
    tx.commit().await?;
    Ok(Json(renewed))
}

/// Take a copy back. A late copy earns a fine for each day past its due date; a student's fine
/// becomes a charge on their fee ledger in the same step, a member of staff's stays on the loan.
#[utoipa::path(
    post,
    path = "/v1/library/loans/{id}/return",
    tag = "library",
    params(("id" = String, Path, description = "The loan")),
    responses(
        (status = 200, body = Loan),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "It has already come back", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(super) async fn give_back(
    State(state): State<AppState>,
    access: Permitted<LibraryEdit>,
    Path(id): Path<String>,
) -> Result<Json<Loan>, AppError> {
    record_id(&id)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let (rules, _, today) = model::desk(conn, &access.workspace_id).await?;
    let loan = held_loan(conn, &access, &id).await?;
    let fine = late_fine(&loan.due_on, &today, rules.fine_per_day);
    sqlx::query(
        "update library_loan set returned_on = $2::date, fine_amount = $3, updated_at = now() at time zone 'utc' where id = $1",
    )
    .bind(&id)
    .bind(&today)
    .bind(fine)
    .execute(&mut *conn)
    .await?;
    sqlx::query("update library_book set copies_available = copies_available + 1 where id = $1")
        .bind(&loan.book_id)
        .execute(&mut *conn)
        .await?;
    let mut fined = None;
    if let (true, Some(student)) = (fine > 0, &loan.student_id) {
        let charge = Uuid::new_v4().to_string();
        sqlx::query(
            "insert into fee_charge (id, workspace_id, student_id, name, amount, due_date) values ($1, $2, $3, $4, $5, $6::date)",
        )
        .bind(&charge)
        .bind(&access.workspace_id)
        .bind(student)
        .bind(fine_charge_name(&loan.title))
        .bind(fine)
        .bind(&today)
        .execute(&mut *conn)
        .await?;
        sqlx::query("update library_loan set fine_charge_id = $2 where id = $1")
            .bind(&id)
            .bind(&charge)
            .execute(&mut *conn)
            .await?;
        fined = Some(charge);
    }
    let back = model::loan(conn, &access.workspace_id, &id, &today).await?;
    if let Some(charge) = &fined {
        crate::ledger::charges_changed(conn, &access, crate::ledger::Scope::Charge(charge)).await?;
    }
    tx.commit().await?;
    Ok(Json(back))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_borrower_names_the_column_it_is_found_by() {
        let pupil = Borrower::Student("s".into());
        let worker = Borrower::Staff("m".into());
        assert_eq!((pupil.id(), pupil.column()), ("s", "student_id"));
        assert_eq!((worker.id(), worker.column()), ("m", "staff_id"));
    }
}
