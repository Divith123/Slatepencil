//! Signing a student up for a meal plan, and ending one.

use api_contract::ApiError;
use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use domain_campus::canteen::{
    EnrolmentState, Period, balance_after, enrolment_problem, enrolment_state, long_date,
};
use persistence::tenant::TenantTx;
use sqlx::{FromRow, PgConnection};
use uuid::Uuid;

use crate::canteen::{
    audit::events::log_event,
    catalogue::plans::{MealEnrolment, enrolment, no_plan},
    model::{Student, find_student},
    policy::{CanteenEdit, WalletsEdit},
    request::menu_input,
    wallets::wallet::{Movement, lock_wallet, post_movement},
};
use crate::{
    error::AppError,
    extract::access::{Access, Permitted},
    http::{JsonBody, record_id},
    shared::workspace_now,
    state::AppState,
};

#[derive(FromRow)]
struct PlanRow {
    id: String,
    name: String,
    slot: String,
    price: i64,
    weekdays: Option<i32>,
    retired: bool,
}

/// The periods a student already has a plan for in a meal.
async fn periods_taken(
    conn: &mut PgConnection,
    workspace: &str,
    student: &str,
    slot: &str,
) -> Result<Vec<Period>, sqlx::Error> {
    let rows: Vec<(String, String)> = sqlx::query_as(
        "select from_day::text, to_day::text from canteen_enrolment
          where workspace_id = $1 and student_id = $2 and slot = $3 and status = 'active'",
    )
    .bind(workspace)
    .bind(student)
    .bind(slot)
    .fetch_all(conn)
    .await?;
    Ok(rows
        .into_iter()
        .map(|(from_day, to_day)| Period { from_day, to_day })
        .collect())
}

/// Writes the enrolment of `student` in `plan` for `period`; returns its id.
async fn insert_enrolment(
    conn: &mut PgConnection,
    access: &Access,
    student: &Student,
    plan: &PlanRow,
    period: &Period,
) -> Result<String, sqlx::Error> {
    let id = Uuid::new_v4().to_string();
    sqlx::query(
        "insert into canteen_enrolment (id, workspace_id, student_id, plan_id, plan_name, slot, weekdays, price,
                                        from_day, to_day, actor_id, actor_name)
         values ($1, $2, $3, $4, $5, $6, $7, $8, $9::date, $10::date, $11, $12)",
    )
    .bind(&id)
    .bind(&access.workspace_id)
    .bind(&student.id)
    .bind(&plan.id)
    .bind(&plan.name)
    .bind(&plan.slot)
    .bind(plan.weekdays)
    .bind(plan.price)
    .bind(&period.from_day)
    .bind(&period.to_day)
    .bind(&access.user.id)
    .bind(&access.user.name)
    .execute(conn)
    .await?;
    Ok(id)
}

/// Sign a student up for a plan and take its price from their wallet, as one step under the
/// wallet's lock. It cannot start in the past, cannot overlap another plan for the same meal, and
/// is refused if the wallet cannot pay, so nobody ends up with a plan that was not paid for or pays
/// twice for the same meal.
#[utoipa::path(
    post,
    path = "/v1/canteen/enrolments",
    tag = "canteen",
    request_body(content = Value, description = "studentId, planId, fromDay, toDay"),
    responses(
        (status = 201, body = MealEnrolment),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, description = "No such student or plan", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "The plan is retired, or the wallet cannot pay", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::canteen) async fn enrol(
    State(state): State<AppState>,
    access: Permitted<CanteenEdit>,
    JsonBody(body): JsonBody,
) -> Result<(StatusCode, Json<MealEnrolment>), AppError> {
    let kept = menu_input::enrol_body(&body)?;
    let workspace = access.workspace_id.as_str();
    let mut tx = TenantTx::begin(&state.pool, workspace).await?;
    let conn = tx.conn();
    let student = find_student(conn, workspace, kept.text("studentId").unwrap_or_default()).await?;
    let today = workspace_now::today(conn, workspace).await?;
    let wallet = lock_wallet(conn, workspace, &student.id).await?;
    let plan: PlanRow = sqlx::query_as(
        "select id, name, slot, price, weekdays, (retired_at is not null) as retired
           from canteen_plan where workspace_id = $1 and id = $2",
    )
    .bind(workspace)
    .bind(kept.text("planId").unwrap_or_default())
    .fetch_optional(&mut *conn)
    .await?
    .ok_or_else(|| ApiError::not_found("That plan does not exist."))?;
    if plan.retired {
        return Err(ApiError::conflict("plan-retired", "That plan is no longer offered.").into());
    }
    let period = Period {
        from_day: kept.text("fromDay").unwrap_or_default().to_owned(),
        to_day: kept.text("toDay").unwrap_or_default().to_owned(),
    };
    let theirs = periods_taken(conn, workspace, &student.id, &plan.slot).await?;
    if let Some(problem) = enrolment_problem(&period, &today, &theirs) {
        return Err(ApiError::invalid(problem).into());
    }
    if balance_after(wallet.balance, -plan.price).is_none() {
        return Err(ApiError::conflict(
            "wallet-short",
            "The wallet does not hold enough for this plan.",
        )
        .into());
    }
    let id = insert_enrolment(conn, &access, &student, &plan, &period).await?;
    post_movement(
        conn,
        &access,
        &wallet,
        &Movement {
            day: &today,
            kind: "plan",
            delta: -plan.price,
            enrolment_id: Some(&id),
            note: &plan.name,
            ..Movement::default()
        },
    )
    .await?;
    log_event(
        conn,
        &access,
        &today,
        "plan.enrolled",
        &format!(
            "{} took the plan {}, {} to {}.",
            student.name,
            plan.name,
            long_date(&period.from_day),
            long_date(&period.to_day)
        ),
        Some(&student.id),
    )
    .await?;
    let made = enrolment(conn, workspace, &id, &today).await?;
    crate::ledger::enrolment_written(conn, &access, &id).await?;
    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(made)))
}

/// What cancelling a plan did to the wallet and the log.
async fn cancelled(
    conn: &mut PgConnection,
    access: &Access,
    student: &Student,
    id: &str,
    today: &str,
) -> Result<(), AppError> {
    let workspace = access.workspace_id.as_str();
    let wallet = lock_wallet(conn, workspace, &student.id).await?;
    let row: Option<(String, i64, String, String)> = sqlx::query_as(
        "update canteen_enrolment set status = 'cancelled', cancelled_at = now() at time zone 'utc',
                cancelled_by_name = $2, updated_at = now() at time zone 'utc'
          where id = $1 and status = 'active'
          returning plan_name, price, from_day::text, to_day::text",
    )
    .bind(id)
    .bind(&access.user.name)
    .fetch_optional(&mut *conn)
    .await?;
    let Some((plan_name, price, first_day, last_day)) = row else {
        return Err(ApiError::conflict(
            "already-cancelled",
            "That meal plan was cancelled already.",
        )
        .into());
    };
    let period = Period {
        from_day: first_day,
        to_day: last_day,
    };
    let not_started = enrolment_state(&period, false, today) == EnrolmentState::Upcoming;
    if not_started {
        let note = format!("{plan_name} cancelled before it started");
        post_movement(
            conn,
            access,
            &wallet,
            &Movement {
                day: today,
                kind: "refund",
                delta: price,
                enrolment_id: Some(id),
                note: &note,
                ..Movement::default()
            },
        )
        .await?;
    }
    let outcome = if not_started {
        " and refunded"
    } else {
        ", with no refund as it had started"
    };
    log_event(
        conn,
        access,
        today,
        "plan.cancelled",
        &format!(
            "The plan {plan_name} of {} was cancelled{outcome}.",
            student.name
        ),
        Some(&student.id),
    )
    .await?;
    Ok(())
}

/// End a meal plan. One that has not started is given back in full. One that has started stops at
/// once and is not refunded, because part of it was used; a correction to the wallet is how a
/// supervisor gives part of it back.
#[utoipa::path(
    post,
    path = "/v1/wallets/enrolments/{id}/cancel",
    tag = "canteen",
    params(("id" = String, Path, description = "The enrolment")),
    responses(
        (status = 200, body = MealEnrolment),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "The plan was cancelled already", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::canteen) async fn cancel(
    State(state): State<AppState>,
    access: Permitted<WalletsEdit>,
    Path(id): Path<String>,
) -> Result<Json<MealEnrolment>, AppError> {
    record_id(&id)?;
    let workspace = access.workspace_id.as_str();
    let mut tx = TenantTx::begin(&state.pool, workspace).await?;
    let conn = tx.conn();
    let student_id: String = sqlx::query_scalar(
        "select student_id from canteen_enrolment where workspace_id = $1 and id = $2",
    )
    .bind(workspace)
    .bind(&id)
    .fetch_optional(&mut *conn)
    .await?
    .ok_or_else(no_plan)?;
    let student = find_student(conn, workspace, &student_id).await?;
    let today = workspace_now::today(conn, workspace).await?;
    cancelled(conn, &access, &student, &id, &today).await?;
    let ended = enrolment(conn, workspace, &id, &today).await?;
    crate::ledger::enrolment_written(conn, &access, &id).await?;
    tx.commit().await?;
    Ok(Json(ended))
}
