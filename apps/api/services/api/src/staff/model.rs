//! A staff member as the API shows them, whether they can sign in, and the reads the routes share.

use std::collections::HashMap;

use api_contract::ApiError;
use authz::roles::{PORTAL_ROLE, role_label};
use serde::Serialize;
use sqlx::{FromRow, PgConnection};
use utoipa::ToSchema;

use crate::error::AppError;

/// The columns of a staff record the API shows.
pub(super) const COLUMNS: &str = "id, employee_id, first_name, last_name, category, designation, department,
    gender, date_of_birth::text as date_of_birth, joined_on::text as joined_on, phone, email, address,
    qualification, status";

/// A person who works at the institution, whether or not they ever sign in.
#[derive(Debug, Clone, Serialize, ToSchema, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct StaffRecord {
    /// The record.
    pub id: String,
    /// The institution's own number for them; unique when given.
    pub employee_id: Option<String>,
    /// Given names.
    pub first_name: String,
    /// Family name.
    pub last_name: String,
    /// `teaching`, `administrative` or `support`.
    pub category: String,
    /// The title they hold.
    pub designation: String,
    /// The team they sit in.
    pub department: String,
    /// `male`, `female` or `other`.
    pub gender: Option<String>,
    /// `YYYY-MM-DD`.
    pub date_of_birth: Option<String>,
    /// `YYYY-MM-DD`.
    pub joined_on: Option<String>,
    /// Digits and a leading `+`.
    pub phone: String,
    /// Lower-cased; unique when given.
    pub email: String,
    /// Where they live.
    pub address: String,
    /// What they studied.
    pub qualification: String,
    /// `active`, `on-leave` or `left`.
    pub status: String,
}

/// Whether a staff member can sign in, judged by their email address.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
#[serde(
    tag = "state",
    rename_all = "lowercase",
    rename_all_fields = "camelCase"
)]
pub enum StaffAccess {
    /// Not a member and not invited.
    None,
    /// Invited and waiting.
    Invited {
        /// The role they were invited as.
        role: String,
        /// What it is called.
        role_label: String,
        /// The invitation.
        invitation_id: String,
        /// Whether the link has run out.
        expired: bool,
    },
    /// Already signs in.
    Member {
        /// Their role.
        role: String,
        /// What it is called.
        role_label: String,
    },
}

/// A staff record and whether they can sign in.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct StaffMember {
    /// The record.
    #[serde(flatten)]
    pub record: StaffRecord,
    /// Whether they can sign in.
    pub access: StaffAccess,
}

/// One staff member.
#[derive(Debug, Serialize, ToSchema)]
pub struct StaffEnvelope {
    /// The member.
    pub staff: StaffMember,
}

/// A page of the register.
#[derive(Debug, Serialize, ToSchema)]
pub struct StaffList {
    /// The members on this page.
    pub staff: Vec<StaffMember>,
    /// How many match in all.
    pub total: i64,
}

/// The form an address is compared in: people type the same address with different capitals and
/// spaces.
pub(super) fn email_key(email: &str) -> String {
    email
        .trim_matches(domain_core::text::is_js_space)
        .to_lowercase()
}

/// Where each address stands: already a member of the workspace (and in which role), invited and
/// waiting, or neither. A member wins over an old invitation. Parents are not staff, so the portal
/// role is ignored on both sides.
pub(super) async fn access_by_email(
    conn: &mut PgConnection,
    workspace: &str,
    emails: &[String],
) -> Result<HashMap<String, StaffAccess>, sqlx::Error> {
    let mut wanted: Vec<String> = emails
        .iter()
        .map(|e| email_key(e))
        .filter(|e| !e.is_empty())
        .collect();
    wanted.sort();
    wanted.dedup();
    let mut found = HashMap::new();
    if wanted.is_empty() {
        return Ok(found);
    }
    let invitations: Vec<(String, String, String, bool)> = sqlx::query_as(
        "select id, email, role, expires_at <= (now() at time zone 'utc') from workspace_invitation
          where workspace_id = $1 and role <> $2 and lower(email) = any($3)",
    )
    .bind(workspace)
    .bind(PORTAL_ROLE)
    .bind(&wanted)
    .fetch_all(&mut *conn)
    .await?;
    for (id, email, role, expired) in invitations {
        found.insert(
            email.to_lowercase(),
            StaffAccess::Invited {
                role_label: label(&role),
                role,
                invitation_id: id,
                expired,
            },
        );
    }
    let members: Vec<(String, String)> = sqlx::query_as(
        r#"select u.email, m.role from workspace_member m join "user" u on u.id = m.user_id
            where m.workspace_id = $1 and m.role <> $2 and lower(u.email) = any($3)"#,
    )
    .bind(workspace)
    .bind(PORTAL_ROLE)
    .bind(&wanted)
    .fetch_all(conn)
    .await?;
    for (email, role) in members {
        found.insert(
            email.to_lowercase(),
            StaffAccess::Member {
                role_label: label(&role),
                role,
            },
        );
    }
    Ok(found)
}

/// What a role is called; an unknown role is shown as it is.
pub(super) fn label(role: &str) -> String {
    role_label(role)
}

/// The access of one address in a map from [`access_by_email`].
pub(super) fn access_for(map: &HashMap<String, StaffAccess>, email: &str) -> StaffAccess {
    map.get(&email_key(email))
        .cloned()
        .unwrap_or(StaffAccess::None)
}

/// A staff record of this institution.
///
/// # Errors
///
/// 404 "That staff member was not found."
pub(super) async fn find_row(
    conn: &mut PgConnection,
    workspace: &str,
    id: &str,
) -> Result<StaffRecord, AppError> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select {COLUMNS} from staff_member where id = $1 and workspace_id = $2"
    )))
    .bind(id)
    .bind(workspace)
    .fetch_optional(conn)
    .await?
    .ok_or_else(|| ApiError::not_found("That staff member was not found.").into())
}

/// A staff record with whether they can sign in.
///
/// # Errors
///
/// 404 "That staff member was not found."
pub(super) async fn get(
    conn: &mut PgConnection,
    workspace: &str,
    id: &str,
) -> Result<StaffMember, AppError> {
    let record = find_row(conn, workspace, id).await?;
    with_access(conn, workspace, record).await
}

/// The record with the access its address holds.
pub(super) async fn with_access(
    conn: &mut PgConnection,
    workspace: &str,
    record: StaffRecord,
) -> Result<StaffMember, AppError> {
    let reach = access_by_email(conn, workspace, std::slice::from_ref(&record.email)).await?;
    Ok(StaffMember {
        access: access_for(&reach, &record.email),
        record,
    })
}
