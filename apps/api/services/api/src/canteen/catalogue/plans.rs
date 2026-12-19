//! Meal plans taken up by students: paid from the wallet once, then honoured at the counter.

use api_contract::ApiError;
use axum::{Json, extract::State};
use domain_campus::canteen::{Period, enrolment_state};
use domain_core::names::full_name;
use persistence::tenant::TenantTx;
use serde::Serialize;
use sqlx::{FromRow, PgConnection};
use utoipa::ToSchema;

use crate::canteen::{policy::CanteenView, request::menu_input};
use crate::{
    error::AppError,
    extract::access::Permitted,
    http::{Page, PageBounds, Params},
    shared::workspace_now,
    state::AppState,
};

/// A student's meal plan.
#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct MealEnrolment {
    /// The enrolment.
    pub id: String,
    /// The student.
    pub student_id: String,
    /// Their name.
    pub student_name: String,
    /// Their admission number.
    pub admission_number: String,
    /// The plan's name when they took it.
    pub plan_name: String,
    /// The meal it covers.
    pub slot: String,
    /// What they paid (minor units).
    pub price: i64,
    /// The weekdays it holds on (a mask; none means every day).
    pub weekdays: Option<i32>,
    /// First day.
    pub from_day: String,
    /// Last day.
    pub to_day: String,
    /// `upcoming`, `running`, `ended` or `cancelled`.
    pub state: &'static str,
    /// Who signed them up.
    pub actor_name: String,
}

/// A page of meal plans taken up.
#[derive(Debug, Serialize, ToSchema)]
pub struct MealEnrolmentList {
    /// The enrolments, the latest start first.
    pub enrolments: Vec<MealEnrolment>,
    /// How many match in all.
    pub total: i64,
}

#[derive(FromRow)]
pub(in crate::canteen) struct Row {
    id: String,
    student_id: String,
    first_name: String,
    last_name: String,
    admission_number: Option<String>,
    plan_name: String,
    slot: String,
    price: i64,
    weekdays: Option<i32>,
    from_day: String,
    to_day: String,
    status: String,
    actor_name: String,
}

pub(in crate::canteen) const SELECT: &str = "select e.id, e.student_id, s.first_name, s.last_name, s.admission_number, e.plan_name,
        e.slot, e.price, e.weekdays, e.from_day::text as from_day, e.to_day::text as to_day, e.status, e.actor_name
   from canteen_enrolment e join student s on s.id = e.student_id";

impl Row {
    pub(in crate::canteen) fn into_enrolment(self, today: &str) -> MealEnrolment {
        let period = Period {
            from_day: self.from_day.clone(),
            to_day: self.to_day.clone(),
        };
        MealEnrolment {
            state: enrolment_state(&period, self.status == "cancelled", today).as_str(),
            student_name: full_name(&self.first_name, Some(&self.last_name)),
            admission_number: self.admission_number.unwrap_or_default(),
            id: self.id,
            student_id: self.student_id,
            plan_name: self.plan_name,
            slot: self.slot,
            price: self.price,
            weekdays: self.weekdays,
            from_day: self.from_day,
            to_day: self.to_day,
            actor_name: self.actor_name,
        }
    }
}

pub(in crate::canteen) async fn enrolment(
    conn: &mut PgConnection,
    workspace: &str,
    id: &str,
    today: &str,
) -> Result<MealEnrolment, AppError> {
    let row: Option<Row> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "{SELECT} where e.workspace_id = $1 and e.id = $2"
    )))
    .bind(workspace)
    .bind(id)
    .fetch_optional(conn)
    .await?;
    row.map(|r| r.into_enrolment(today)).ok_or_else(no_plan)
}

pub(in crate::canteen) fn no_plan() -> AppError {
    ApiError::not_found("That meal plan does not exist.").into()
}

/// Meal plans taken up by students, filtered by student and by where they stand.
#[utoipa::path(
    get,
    path = "/v1/canteen/enrolments",
    tag = "canteen",
    params(
        ("studentId" = Option<String>, Query, description = "One student's plans"),
        ("state" = Option<String>, Query, description = "upcoming, running, ended or cancelled"),
        ("limit" = Option<i64>, Query, description = "1 to 200, default 100"),
        ("offset" = Option<i64>, Query, description = "Rows to skip"),
    ),
    responses(
        (status = 200, body = MealEnrolmentList),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::canteen) async fn list(
    State(state): State<AppState>,
    access: Permitted<CanteenView>,
    params: Params,
) -> Result<Json<MealEnrolmentList>, AppError> {
    let query = crate::canteen::request::input::query(&params, menu_input::enrolments_query)?;
    let page = Page::read(
        params.get("limit"),
        params.get("offset"),
        PageBounds::default(),
    );
    let filter = "e.workspace_id = $1 and ($3::text is null or e.student_id = $3)
        and ($4::text is null or case $4
              when 'upcoming' then e.status = 'active' and e.from_day > $2::date
              when 'running' then e.status = 'active' and e.from_day <= $2::date and e.to_day >= $2::date
              when 'ended' then e.status = 'active' and e.to_day < $2::date
              when 'cancelled' then e.status = 'cancelled'
            end)";
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let today = workspace_now::today(conn, &access.workspace_id).await?;
    let rows: Vec<Row> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "{SELECT} where {filter} order by e.from_day desc, e.created_at desc, e.id limit $5 offset $6"
    )))
    .bind(&access.workspace_id)
    .bind(&today)
    .bind(query.text("studentId"))
    .bind(query.text("state"))
    .bind(page.limit)
    .bind(page.offset)
    .fetch_all(&mut *conn)
    .await?;
    let total = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
        "select count(*) from canteen_enrolment e where {filter}"
    )))
    .bind(&access.workspace_id)
    .bind(&today)
    .bind(query.text("studentId"))
    .bind(query.text("state"))
    .fetch_one(conn)
    .await?;
    Ok(Json(MealEnrolmentList {
        enrolments: rows.into_iter().map(|r| r.into_enrolment(&today)).collect(),
        total,
    }))
}
