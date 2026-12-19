//! Club reads, writes and membership.

mod members;
mod write;

use api_contract::ApiError;
use axum::{
    Json,
    extract::{Path, State},
};
use persistence::tenant::TenantTx;
use serde::Serialize;
use sqlx::{FromRow, PgConnection};
use utoipa::ToSchema;
use utoipa_axum::{router::OpenApiRouter, routes};

use super::{EventsView, model::CLUB_GONE};
use crate::{error::AppError, extract::access::Permitted, http::record_id, state::AppState};

/// A club.
#[derive(Debug, Clone, Serialize, ToSchema, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct Club {
    /// The club.
    pub id: String,
    /// Its name.
    pub name: String,
    /// What it does.
    pub description: String,
    /// When it meets, in words.
    pub meets: String,
    /// The member of staff who looks after it.
    pub advisor_id: Option<String>,
    /// Their name.
    pub advisor_name: Option<String>,
    /// The most members, or null for no limit.
    pub capacity: Option<i32>,
    /// `active` or `archived`.
    pub status: String,
    /// How many students belong to it.
    pub members: i64,
    /// Counts up each time the details change.
    pub revision: i32,
}

/// `{ "club": … }`.
#[derive(Debug, Serialize, ToSchema)]
pub struct ClubEnvelope {
    /// The club.
    pub club: Club,
}

/// The clubs.
#[derive(Debug, Serialize, ToSchema)]
pub struct ClubList {
    /// Active clubs first, then archived ones, each by name.
    pub clubs: Vec<Club>,
}

/// A student in a club.
#[derive(Debug, Clone, Serialize, ToSchema, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct ClubMember {
    /// The student's own record.
    pub student_id: String,
    /// Their name.
    pub name: String,
    /// Their admission number.
    pub reference: String,
    /// Their class.
    pub class_name: String,
    /// `member`, `captain` or `secretary`.
    pub role: String,
    /// The day they joined, `YYYY-MM-DD`.
    pub joined_on: String,
}

/// The members of a club.
#[derive(Debug, Serialize, ToSchema)]
pub struct ClubMemberList {
    /// Captains and secretaries first, then by name.
    pub members: Vec<ClubMember>,
}

const COLUMNS: &str = "c.id, c.name, c.description, c.meets, c.advisor_id,
    trim(m.first_name || ' ' || m.last_name) as advisor_name, c.capacity, c.status,
    (select count(*) from club_member b where b.club_id = c.id) as members, c.revision";
const FROM: &str = "club c left join staff_member m on m.id = c.advisor_id";

async fn get(conn: &mut PgConnection, workspace: &str, id: &str) -> Result<Club, AppError> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select {COLUMNS} from {FROM} where c.id = $1 and c.workspace_id = $2"
    )))
    .bind(id)
    .bind(workspace)
    .fetch_optional(conn)
    .await?
    .ok_or_else(|| ApiError::not_found(CLUB_GONE).into())
}

/// The clubs.
#[utoipa::path(
    get,
    path = "/v1/clubs",
    tag = "events",
    responses(
        (status = 200, body = ClubList),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
async fn list(
    State(state): State<AppState>,
    access: Permitted<EventsView>,
) -> Result<Json<ClubList>, AppError> {
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let clubs = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select {COLUMNS} from {FROM} where c.workspace_id = $1
          order by (c.status = 'archived'), lower(c.name), c.id"
    )))
    .bind(&access.workspace_id)
    .fetch_all(&mut *tx.conn())
    .await?;
    Ok(Json(ClubList { clubs }))
}

/// One club.
#[utoipa::path(
    get,
    path = "/v1/clubs/{id}",
    tag = "events",
    params(("id" = String, Path, description = "The club")),
    responses(
        (status = 200, body = ClubEnvelope),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
async fn one(
    State(state): State<AppState>,
    access: Permitted<EventsView>,
    Path(id): Path<String>,
) -> Result<Json<ClubEnvelope>, AppError> {
    record_id(&id)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let club = get(tx.conn(), &access.workspace_id, &id).await?;
    Ok(Json(ClubEnvelope { club }))
}

/// Club management and membership routes.
pub(super) fn routes() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(list, write::create))
        .routes(routes!(one, write::update, write::archive))
        .routes(routes!(members::list, members::add))
        .routes(routes!(members::change, members::remove))
}
