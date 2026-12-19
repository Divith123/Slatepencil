//! Sharing a group's report cards with the families, or taking them back.

use api_contract::ApiError;
use axum::{Json, extract::State};
use persistence::tenant::TenantTx;
use serde::Serialize;
use serde_json::{Value, json};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::report_cards::{input, model, model::Scope, policy::ReportCardsEdit};
use crate::{
    error::AppError,
    extract::access::{Access, Permitted},
    http::JsonBody,
    shared::activity::{self, Entry, esc},
    state::AppState,
};

/// Whether a group's cards are shared now.
#[derive(Debug, Serialize, ToSchema)]
pub struct CardsReleased {
    /// True when the families can see them.
    pub released: bool,
}

async fn set_released(
    state: &AppState,
    access: &Access,
    body: &Value,
    released: bool,
) -> Result<Json<CardsReleased>, AppError> {
    let kept = input::release_body(body)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let group = model::group_of(conn, &access.workspace_id, kept.text("classId"), false).await?;
    let Scope { year, term } = model::scope(
        conn,
        &access.workspace_id,
        kept.text("yearId"),
        kept.text("termId"),
    )
    .await?;
    model::assert_open(&year)?;
    let term_id = term.as_ref().map(|t| t.id.as_str());
    let changed = if released {
        if model::release_of(conn, &group.id, &year.id, term_id)
            .await?
            .is_some()
        {
            false
        } else {
            share(conn, access, &group.id, &year.id, term_id, term.as_ref()).await?
        }
    } else {
        sqlx::query(
            "delete from report_release
              where class_id = $1 and academic_year_id = $2 and period_id is not distinct from $3",
        )
        .bind(&group.id)
        .bind(&year.id)
        .bind(term_id)
        .execute(&mut *conn)
        .await?
        .rows_affected()
            > 0
    };
    if changed {
        let during = term.as_ref().map_or_else(
            || esc(&year.name),
            |t| format!("{} {}", esc(&year.name), esc(&t.name)),
        );
        activity::log(
            conn,
            access,
            &Entry {
                target_type: "class",
                target_id: &group.id,
                kind: if released {
                    "report_card.released"
                } else {
                    "report_card.unreleased"
                },
                summary: format!(
                    "{} the {{reportCard.many}} of {} for {during}",
                    if released { "shared" } else { "took back" },
                    esc(&group.name)
                ),
                details: json!({"classId": group.id, "yearId": year.id, "termId": term_id}),
            },
        )
        .await?;
    }
    tx.commit().await?;
    Ok(Json(CardsReleased { released }))
}

/// Shares the cards, once some exam of the group has its results published; returns whether a row was written.
async fn share(
    conn: &mut sqlx::PgConnection,
    access: &Access,
    class_id: &str,
    year_id: &str,
    term_id: Option<&str>,
    term: Option<&model::ReportCardTerm>,
) -> Result<bool, AppError> {
    let published: i64 = sqlx::query_scalar(
        "select count(*) from exam
          where class_id = $1 and academic_year_id = $2 and status = 'published'
            and ($3::text is null or start_date between $3::date and $4::date)",
    )
    .bind(class_id)
    .bind(year_id)
    .bind(term.map(|t| t.start_date.as_str()))
    .bind(term.map(|t| t.end_date.as_str()))
    .fetch_one(&mut *conn)
    .await?;
    if published == 0 {
        return Err(ApiError::conflict(
            "nothing-to-share",
            "There is nothing to share yet: no {exam} of this {group} has its results published.",
        )
        .into());
    }
    let made = sqlx::query(
        "insert into report_release (id, workspace_id, class_id, academic_year_id, period_id, released_by_name)
         values ($1, $2, $3, $4, $5, $6) on conflict do nothing",
    )
    .bind(Uuid::new_v4().to_string())
    .bind(&access.workspace_id)
    .bind(class_id)
    .bind(year_id)
    .bind(term_id)
    .bind(&access.user.name)
    .execute(conn)
    .await?;
    Ok(made.rows_affected() > 0)
}

/// Share a group's report cards with the families.
#[utoipa::path(
    post,
    path = "/v1/report-cards/release",
    tag = "report-cards",
    request_body(content = Value, description = "classId; yearId?, termId?"),
    responses(
        (status = 200, body = CardsReleased),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "The year is closed, or no exam of the group is published", body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::report_cards) async fn release(
    State(state): State<AppState>,
    access: Permitted<ReportCardsEdit>,
    JsonBody(body): JsonBody,
) -> Result<Json<CardsReleased>, AppError> {
    set_released(&state, &access, &body, true).await
}

/// Take a group's report cards back from the families.
#[utoipa::path(
    post,
    path = "/v1/report-cards/unrelease",
    tag = "report-cards",
    request_body(content = Value, description = "classId; yearId?, termId?"),
    responses(
        (status = 200, body = CardsReleased),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "The year is closed", body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::report_cards) async fn unrelease(
    State(state): State<AppState>,
    access: Permitted<ReportCardsEdit>,
    JsonBody(body): JsonBody,
) -> Result<Json<CardsReleased>, AppError> {
    set_released(&state, &access, &body, false).await
}
