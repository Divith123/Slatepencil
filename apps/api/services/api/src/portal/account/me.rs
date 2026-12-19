//! Who is signed in, their children, and the overview that opens the portal.

use axum::{
    Json,
    extract::{Path, State},
};
use domain_academic::attendance::{Counts, attendance_percent};
use persistence::tenant::TenantTx;
use sqlx::PgConnection;

use crate::portal::{
    account::notices::page_of,
    family::fees::money_of,
    model::{
        PortalCardAttendance, PortalCardFees, PortalChild, PortalChildCard, PortalChildEnvelope,
        PortalMe, PortalOverview, own, school,
    },
};
use crate::{
    error::AppError,
    extract::kinds::Parent,
    http::{Page, PageBounds, record_id},
    shared::workspace_now,
    state::AppState,
};

/// The notices the overview shows.
const OVERVIEW_NOTICES: i64 = 3;

/// The marks of a child between two days, as counts.
pub(in crate::portal) async fn counts_between(
    conn: &mut PgConnection,
    workspace: &str,
    student: &str,
    (from, to): (&str, &str),
) -> Result<Counts, sqlx::Error> {
    if from > to {
        return Ok(Counts::default());
    }
    let (present, late, absent, leave): (i64, i64, i64, i64) = sqlx::query_as(
        "select count(*) filter (where status = 'present'), count(*) filter (where status = 'late'),
                count(*) filter (where status = 'absent'), count(*) filter (where status = 'leave')
           from attendance_record
          where workspace_id = $1 and student_id = $2 and date >= $3::date and date <= $4::date",
    )
    .bind(workspace)
    .bind(student)
    .bind(from)
    .bind(to)
    .fetch_one(conn)
    .await?;
    Ok(Counts {
        present,
        late,
        absent,
        leave,
    })
}

/// The parent, their school and their children: what every portal page frames itself with.
#[utoipa::path(
    get,
    path = "/v1/portal/me",
    tag = "portal",
    responses(
        (status = 200, body = PortalMe),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::portal) async fn me(
    State(state): State<AppState>,
    parent: Parent,
) -> Result<Json<PortalMe>, AppError> {
    let mut tx = TenantTx::begin(&state.pool, &parent.workspace_id).await?;
    let school = school(tx.conn(), &parent.workspace_id).await?;
    Ok(Json(PortalMe {
        parent_name: parent.user.name.clone(),
        school,
        children: parent.children.iter().map(PortalChild::from).collect(),
    }))
}

/// The parent's children with this month so far, and the latest notices.
#[utoipa::path(
    get,
    path = "/v1/portal/overview",
    tag = "portal",
    responses(
        (status = 200, body = PortalOverview),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::portal) async fn overview(
    State(state): State<AppState>,
    parent: Parent,
) -> Result<Json<PortalOverview>, AppError> {
    let workspace = parent.workspace_id.as_str();
    let mut tx = TenantTx::begin(&state.pool, workspace).await?;
    let conn = tx.conn();
    let today = workspace_now::today(conn, workspace).await?;
    let month_start = format!("{}-01", today.get(..7).unwrap_or_default());
    let school = school(conn, workspace).await?;
    let mut children = Vec::with_capacity(parent.children.len());
    for child in &parent.children {
        let counts = counts_between(conn, workspace, &child.id, (&month_start, &today)).await?;
        let money = money_of(conn, workspace, &child.id, &today).await?;
        children.push(PortalChildCard {
            child: PortalChild::from(child),
            attendance: PortalCardAttendance {
                percent: attendance_percent(&counts),
                marked: counts.marked(),
                absent: counts.absent,
            },
            fees: PortalCardFees {
                owed: money.owed,
                overdue: money.overdue,
            },
        });
    }
    let notices = page_of(
        conn,
        &parent,
        Page::read(
            Some(&OVERVIEW_NOTICES.to_string()),
            None,
            PageBounds::default(),
        ),
    )
    .await?
    .notices;
    Ok(Json(PortalOverview {
        parent_name: parent.user.name.clone(),
        school,
        today,
        children,
        notices,
    }))
}

/// One of the parent's children. Anyone else's student is not found.
#[utoipa::path(
    get,
    path = "/v1/portal/children/{id}",
    tag = "portal",
    params(("id" = String, Path, description = "The child")),
    responses(
        (status = 200, body = PortalChildEnvelope),
        (status = 404, description = "Not one of the parent's children", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::portal) async fn child(
    parent: Parent,
    Path(id): Path<String>,
) -> Result<Json<PortalChildEnvelope>, AppError> {
    record_id(&id)?;
    Ok(Json(PortalChildEnvelope {
        child: own(&parent, &id)?,
    }))
}
