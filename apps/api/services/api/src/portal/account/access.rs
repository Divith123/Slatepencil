//! The school's side of the parent portal: who among a student's guardians has been invited, and
//! who has an account; inviting guardians and taking their access away.
//!
//! Nothing is stored beside the invitation and the member row the sign-up already makes, so
//! removing an address from a guardian record is all it takes to end their access. The invitation
//! mail is announced through the outbox by the staff module's `issue`; nothing is sent here.

use std::collections::HashMap;

use api_contract::ApiError;
use axum::{
    Json,
    extract::{Path, State},
};
use domain_institution::portal::portal_status;
use persistence::tenant::TenantTx;
use serde::Serialize;
use serde_json::json;
use sqlx::PgConnection;
use utoipa::ToSchema;

use crate::{
    error::AppError,
    extract::access::{Access, Permitted},
    http::{Done, record_id},
    shared::activity::{self, Entry, esc},
    shared::policies::{StudentsEdit, StudentsView},
    staff::record_security_event,
    state::AppState,
};

pub(in crate::portal) const PORTAL_ROLE: &str = authz::roles::PORTAL_ROLE;

/// Where a guardian stands with the portal.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct GuardianAccess {
    /// The guardian record.
    pub guardian_id: String,
    /// `none`, `invited`, `expired` or `active`.
    pub status: &'static str,
}

/// `{ "guardians": [ … ] }`.
#[derive(Debug, Serialize, ToSchema)]
pub struct GuardianAccessList {
    /// One entry for each guardian of the student.
    pub guardians: Vec<GuardianAccess>,
}

/// The invitations to the institution: address to role and the moment it stops working.
pub(in crate::portal) type Pending = HashMap<String, (String, i64)>;

/// The form an address is compared in (`emailKey`).
pub(in crate::portal) fn email_key(email: &str) -> String {
    email.trim().to_lowercase()
}

/// The accounts with these addresses that belong to the institution: address to role.
pub(in crate::portal) async fn memberships(
    conn: &mut PgConnection,
    workspace: &str,
    keys: &[String],
) -> Result<HashMap<String, String>, sqlx::Error> {
    if keys.is_empty() {
        return Ok(HashMap::new());
    }
    let rows: Vec<(String, String)> = sqlx::query_as(
        r#"select lower(u.email), m.role from "user" u join workspace_member m on m.user_id = u.id
            where lower(u.email) = any($1) and m.workspace_id = $2"#,
    )
    .bind(keys)
    .bind(workspace)
    .fetch_all(conn)
    .await?;
    Ok(rows.into_iter().collect())
}

/// The invitations to the institution for these addresses: address to role and the moment it
/// stops working (milliseconds since the epoch).
pub(in crate::portal) async fn invitations(
    conn: &mut PgConnection,
    workspace: &str,
    keys: &[String],
) -> Result<Pending, sqlx::Error> {
    if keys.is_empty() {
        return Ok(HashMap::new());
    }
    let rows: Vec<(String, String, i64)> = sqlx::query_as(
        "select email, role, (extract(epoch from expires_at) * 1000)::bigint from workspace_invitation
          where workspace_id = $1 and lower(email) = any($2)",
    )
    .bind(workspace)
    .bind(keys)
    .fetch_all(conn)
    .await?;
    Ok(rows
        .into_iter()
        .map(|(email, role, expires)| (email_key(&email), (role, expires)))
        .collect())
}

/// Where each of a student's guardians stands with the portal.
#[utoipa::path(
    get,
    path = "/v1/portal-access/students/{studentId}",
    tag = "portal",
    params(("studentId" = String, Path, description = "The student")),
    responses(
        (status = 200, body = GuardianAccessList),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::portal) async fn for_student(
    State(state): State<AppState>,
    access: Permitted<StudentsView>,
    Path(student_id): Path<String>,
) -> Result<Json<GuardianAccessList>, AppError> {
    record_id(&student_id)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let rows: Vec<(String, String)> = sqlx::query_as(
        "select g.id, g.email from guardian g join student s on s.id = g.student_id
          where g.student_id = $1 and s.workspace_id = $2 order by g.is_primary desc, g.created_at, g.id",
    )
    .bind(&student_id)
    .bind(&access.workspace_id)
    .fetch_all(&mut *conn)
    .await?;
    let mut keys: Vec<String> = Vec::new();
    for key in rows.iter().map(|(_, email)| email_key(email)) {
        if !key.is_empty() && !keys.contains(&key) {
            keys.push(key);
        }
    }
    let members = memberships(conn, &access.workspace_id, &keys).await?;
    let pending = invitations(conn, &access.workspace_id, &keys).await?;
    let now: i64 =
        sqlx::query_scalar("select (extract(epoch from clock_timestamp()) * 1000)::bigint")
            .fetch_one(conn)
            .await?;
    let guardians = rows
        .into_iter()
        .map(|(id, email)| {
            let key = email_key(&email);
            let status = if key.is_empty() {
                "none"
            } else {
                portal_status(
                    members.get(&key).is_some_and(|role| role == PORTAL_ROLE),
                    pending.get(&key).map(|(_, expires)| *expires),
                    now,
                )
            };
            GuardianAccess {
                guardian_id: id,
                status,
            }
        })
        .collect();
    Ok(Json(GuardianAccessList { guardians }))
}

async fn withdraw(
    conn: &mut PgConnection,
    access: &Access,
    key: &str,
    guardian_id: &str,
    row: &(String, String, String),
) -> Result<bool, AppError> {
    let (name, student, _) = row;
    let withdrawn: Vec<String> = if key.is_empty() {
        Vec::new()
    } else {
        sqlx::query_scalar(
            "delete from workspace_invitation where workspace_id = $1 and role = $2 and lower(email) = $3 returning id",
        )
        .bind(&access.workspace_id)
        .bind(PORTAL_ROLE)
        .bind(key)
        .fetch_all(&mut *conn)
        .await?
    };
    let members: Vec<String> = if key.is_empty() {
        Vec::new()
    } else {
        sqlx::query_scalar(
            r#"select m.id from workspace_member m join "user" u on u.id = m.user_id
                where m.workspace_id = $1 and m.role = $2 and lower(u.email) = $3 for update of m"#,
        )
        .bind(&access.workspace_id)
        .bind(PORTAL_ROLE)
        .bind(key)
        .fetch_all(&mut *conn)
        .await?
    };
    if !members.is_empty() {
        sqlx::query("delete from workspace_member where id = any($1)")
            .bind(&members)
            .execute(&mut *conn)
            .await?;
    }
    if withdrawn.is_empty() && members.is_empty() {
        return Err(ApiError::not_found("That {guardian} has no portal access to remove.").into());
    }
    let had_account = !members.is_empty();
    let said = if had_account {
        format!("removed {}'s access to the parent portal", esc(name))
    } else {
        format!("withdrew the parent portal invitation to {}", esc(name))
    };
    record_security_event(
        conn,
        access,
        "portal.access-removed",
        &said,
        &json!({"guardianId": guardian_id, "studentId": student, "hadAccount": had_account}),
    )
    .await?;
    activity::log(
        conn,
        access,
        &Entry {
            target_type: "student",
            target_id: student,
            kind: "portal.removed",
            summary: said,
            details: json!({}),
        },
    )
    .await?;
    Ok(had_account)
}

/// Take a guardian's portal access away, or withdraw the invitation.
#[utoipa::path(
    delete,
    path = "/v1/portal-access/guardians/{guardianId}",
    tag = "portal",
    params(("guardianId" = String, Path, description = "The guardian record")),
    responses(
        (status = 200, body = Done),
        (status = 404, description = "No such guardian, or they have no portal access", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::portal) async fn revoke(
    State(state): State<AppState>,
    access: Permitted<StudentsEdit>,
    Path(guardian_id): Path<String>,
) -> Result<Json<Done>, AppError> {
    record_id(&guardian_id)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let row: (String, String, String) = {
        let found: Option<(String, String, String)> = sqlx::query_as(
            "select g.name, g.student_id, g.email from guardian g join student s on s.id = g.student_id
              where g.id = $1 and s.workspace_id = $2",
        )
        .bind(&guardian_id)
        .bind(&access.workspace_id)
        .fetch_optional(&mut *conn)
        .await?;
        found.ok_or_else(|| ApiError::not_found("That {guardian} was not found."))?
    };
    let key = email_key(&row.2);
    withdraw(conn, &access, &key, &guardian_id, &row).await?;
    tx.commit().await?;
    Ok(Json(Done::ok()))
}
