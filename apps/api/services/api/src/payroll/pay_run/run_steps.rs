//! The steps a pay run takes after the draft: reviewed, approved, posted. Nobody signs alone: the
//! person who prepared a run never reviews it, neither the preparer nor the reviewer approves or
//! posts it, and nobody signs a run whose payslip for themselves carries a line they added.
//!
//! Each step is one transaction that holds the run, moves it with a conditional update, writes the
//! person and the moment on the run itself (the approval history is the four `*_by`/`*_at`
//! pairs, which a later step never overwrites) and one timeline entry, and keeps the caller's
//! `Idempotency-Key`: a retry of a step that landed answers with the run as it stands.

use api_contract::ApiError;
use axum::{
    Json,
    extract::{Path, State},
    http::HeaderMap,
    response::{IntoResponse, Response},
};
use persistence::tenant::TenantTx;
use serde_json::json;
use sqlx::PgConnection;

use crate::payroll::{
    model::PayRunDetail, pay_run::replay, pay_run::run_read, policy::PayrollEdit, shared::own_staff,
};
use crate::{
    error::AppError,
    extract::access::{Access, Permitted},
    http::record_id,
    shared::activity::{self, Entry},
    state::AppState,
};

/// One step of the way to a posted run.
#[derive(Clone, Copy)]
enum Step {
    Review,
    Approve,
    Post,
}

impl Step {
    const fn name(self) -> &'static str {
        match self {
            Self::Review => "review",
            Self::Approve => "approve",
            Self::Post => "post",
        }
    }

    const fn operation(self) -> &'static str {
        match self {
            Self::Review => "payroll.run.review",
            Self::Approve => "payroll.run.approve",
            Self::Post => "payroll.run.post",
        }
    }

    /// Where the run must stand, and where it stands after.
    const fn moves(self) -> (&'static str, &'static str) {
        match self {
            Self::Review => ("draft", "reviewed"),
            Self::Approve => ("reviewed", "approved"),
            Self::Post => ("approved", "posted"),
        }
    }

    const fn wrong_state(self) -> &'static str {
        match self {
            Self::Review => "That run has already been reviewed.",
            Self::Approve => "A run is approved once it has been reviewed.",
            Self::Post => "A run is posted once it has been approved.",
        }
    }

    const fn signed_alone(self) -> &'static str {
        match self {
            Self::Review => "Nobody reviews a run they prepared. Ask someone else.",
            Self::Approve => "Nobody approves a run they prepared or reviewed.",
            Self::Post => "Nobody posts a run they prepared or reviewed.",
        }
    }

    /// The statement that moves the run; `$1` is the run, `$2` and `$3` the person.
    const fn update(self) -> &'static str {
        match self {
            Self::Review => {
                "update pay_run set status = 'reviewed', reviewed_by_id = $2, reviewed_by_name = $3,
                        reviewed_at = now() at time zone 'utc', updated_at = now() at time zone 'utc'
                  where id = $1 and status = 'draft'"
            }
            Self::Approve => {
                "update pay_run set status = 'approved', approved_by_id = $2, approved_by_name = $3,
                        approved_at = now() at time zone 'utc', updated_at = now() at time zone 'utc'
                  where id = $1 and status = 'reviewed'"
            }
            Self::Post => {
                "update pay_run set status = 'posted', posted_by_id = $2, posted_by_name = $3,
                        posted_at = now() at time zone 'utc', updated_at = now() at time zone 'utc'
                  where id = $1 and status = 'approved'"
            }
        }
    }
}

#[derive(sqlx::FromRow)]
struct Held {
    year: i32,
    month: i32,
    status: String,
    prepared_by_id: Option<String>,
    reviewed_by_id: Option<String>,
}

/// Refuses the actor whose own payslip in this run carries a line they added.
async fn refuse_own_lines(
    conn: &mut PgConnection,
    access: &Access,
    run: &str,
) -> Result<(), AppError> {
    let Some(own) = own_staff(conn, access).await? else {
        return Ok(());
    };
    let added: bool = sqlx::query_scalar(
        "select exists (select 1 from payslip s join payslip_line l on l.slip_id = s.id
                         where s.run_id = $1 and s.staff_id = $2 and l.added_by_id = $3)",
    )
    .bind(run)
    .bind(&own.id)
    .bind(&access.member_id)
    .fetch_one(conn)
    .await?;
    if added {
        return Err(ApiError::Forbidden(
            "Nobody approves their own pay. Your own payslip in this run carries a line you added."
                .to_owned(),
        )
        .into());
    }
    Ok(())
}

/// Moves the run and, when it is posted, marks the claims it carried as paid.
async fn apply(
    conn: &mut PgConnection,
    access: &Access,
    id: &str,
    step: Step,
) -> Result<(), AppError> {
    let workspace = &access.workspace_id;
    let moved = sqlx::query(step.update())
        .bind(id)
        .bind(&access.member_id)
        .bind(&access.user.name)
        .execute(&mut *conn)
        .await?;
    if moved.rows_affected() != 1 {
        return Err(ApiError::conflict("run-wrong-state", step.wrong_state()).into());
    }
    if matches!(step, Step::Post) {
        sqlx::query(
            "update reimbursement set status = 'paid', paid_through_run_id = $1, updated_at = now() at time zone 'utc'
              where workspace_id = $2 and id in (select l.claim_id from payslip_line l
                                                   join payslip s on s.id = l.slip_id
                                                  where s.run_id = $1 and l.claim_id is not null)",
        )
        .bind(id)
        .bind(workspace)
        .execute(&mut *conn)
        .await?;
    }
    Ok(())
}

/// Takes the step on a run.
async fn advance(
    state: &AppState,
    access: &Access,
    id: &str,
    headers: &HeaderMap,
    step: Step,
) -> Result<Response, AppError> {
    record_id(id)?;
    let attempt = replay::attempt(
        headers,
        step.operation(),
        &json!({"run": id, "step": step.name()}),
    )?;
    let workspace = &access.workspace_id;
    let mut tx = TenantTx::begin(&state.pool, workspace).await?;
    let conn = tx.conn();
    if let Some(attempt) = &attempt
        && let Some(run) = replay::earlier(conn, workspace, attempt).await?
    {
        return Ok(replay::replayed(
            run_read::detail(conn, workspace, &run).await?,
        ));
    }
    // Hold the run, then read what the decision rests on.
    sqlx::query("select 1 from pay_run where id = $1 and workspace_id = $2 for update")
        .bind(id)
        .bind(workspace)
        .fetch_optional(&mut *conn)
        .await?
        .ok_or_else(|| ApiError::not_found("That pay run is not on file."))?;
    let run: Held = sqlx::query_as(
        "select year, month, status, prepared_by_id, reviewed_by_id from pay_run where id = $1",
    )
    .bind(id)
    .fetch_one(&mut *conn)
    .await?;
    let (from, to) = step.moves();
    if run.status != from {
        return Err(ApiError::conflict("run-wrong-state", step.wrong_state()).into());
    }
    refuse_own_lines(conn, access, id).await?;
    let me = Some(access.member_id.as_str());
    let signed_alone = match step {
        Step::Review => run.prepared_by_id.as_deref() == me,
        Step::Approve | Step::Post => {
            run.prepared_by_id.as_deref() == me || run.reviewed_by_id.as_deref() == me
        }
    };
    if signed_alone {
        return Err(ApiError::Forbidden(step.signed_alone().to_owned()).into());
    }
    apply(conn, access, id, step).await?;
    activity::log(
        conn,
        access,
        &Entry {
            target_type: "pay_run",
            target_id: id,
            kind: &format!("payroll.run.{to}"),
            summary: format!(
                "{} the pay run for {}-{:02}",
                step_verb(step),
                run.year,
                run.month
            ),
            details: json!({"year": run.year, "month": run.month, "from": from, "to": to}),
        },
    )
    .await?;
    if let Some(attempt) = &attempt {
        replay::remember(conn, workspace, attempt, id).await?;
    }
    let detail = run_read::detail(conn, workspace, id).await?;
    if matches!(step, Step::Post) {
        crate::ledger::run_posted(conn, access, id).await?;
    }
    tx.commit().await?;
    Ok(Json(detail).into_response())
}

const fn step_verb(step: Step) -> &'static str {
    match step {
        Step::Review => "reviewed",
        Step::Approve => "approved",
        Step::Post => "posted",
    }
}

macro_rules! step_route {
    ($(#[$doc:meta])* $name:ident, $step:expr, $path:literal, $conflict:literal) => {
        $(#[$doc])*
        ///
        /// Send an `Idempotency-Key` header so a retry after a timeout answers with the run as it
        /// stands (200 with `Idempotent-Replay: true`) instead of refusing a step already taken.
        #[utoipa::path(
            post,
            path = $path,
            tag = "payroll",
            params(
                ("id" = String, Path, description = "The run"),
                ("Idempotency-Key" = Option<String>, Header, description = "8 to 64 of A-Z a-z 0-9 . _ : -"),
            ),
            responses(
                (status = 200, body = PayRunDetail),
                (status = 400, description = "The key is not in a usable form", body = api_contract::Problem, content_type = "application/problem+json"),
                (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
                (status = 403, description = "The person signing had a hand in the run", body = api_contract::Problem, content_type = "application/problem+json"),
                (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
                (status = 409, description = $conflict, body = api_contract::Problem, content_type = "application/problem+json"),
            ),
            security(("session" = []))
        )]
        pub(in crate::payroll) async fn $name(
            State(state): State<AppState>,
            access: Permitted<PayrollEdit>,
            Path(id): Path<String>,
            headers: HeaderMap,
        ) -> Result<Response, AppError> {
            advance(&state, &access, &id, &headers, $step).await
        }
    };
}

step_route!(
    /// Lock the numbers for review; never one's own preparation.
    review,
    Step::Review,
    "/v1/payroll/runs/{id}/review",
    "The run is past the draft, or the key was used for another request"
);
step_route!(
    /// Approve the run for payment; never one's own adjustment.
    approve,
    Step::Approve,
    "/v1/payroll/runs/{id}/approve",
    "The run has not been reviewed, or is past that, or the key was used for another request"
);
step_route!(
    /// Post the run: the end of the line, read by the journal. Claims it carried are marked paid.
    post,
    Step::Post,
    "/v1/payroll/runs/{id}/post",
    "The run has not been approved, or is posted already, or the key was used for another request"
);
