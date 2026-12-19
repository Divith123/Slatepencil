//! The record an address names, and who may reach what is attached to it (the legacy
//! `RecordAccessGuard`, whose rules this replicates).
//!
//! The kind of record is in the address (`/v1/records/students/…`), so the permission that applies
//! depends on it: students, staff and applicants each have their own. A route that reads asks for
//! the kind's `view`, a route that changes asks for its `edit`. The record must also exist in the
//! caller's institution; another institution's record is a 404, never a 403.

use std::{collections::HashMap, marker::PhantomData};

use api_contract::ApiError;
use authz::roles::can;
use axum::{
    extract::{FromRequestParts, Path},
    http::request::Parts,
};
use persistence::tenant::TenantTx;

use crate::{
    error::AppError,
    extract::access::{Access, resolve},
    state::AppState,
};

/// A kind of record that can carry notes, tasks, files, meetings and a timeline, with the
/// permissions that decide who may read and who may change what is attached to it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Kind {
    /// What is stored: `student`, `staff` or `applicant`.
    pub name: &'static str,
    /// The table the record itself lives in.
    table: &'static str,
    /// Read what is attached.
    pub view: &'static str,
    /// Add and change what is attached.
    pub edit: &'static str,
    /// Remove what somebody else attached.
    pub remove: &'static str,
}

const STUDENT: Kind = Kind {
    name: "student",
    table: "student",
    view: "students.view",
    edit: "students.edit",
    remove: "students.delete",
};
const STAFF: Kind = Kind {
    name: "staff",
    table: "staff_member",
    view: "staff.view",
    edit: "staff.edit",
    remove: "staff.delete",
};
const APPLICANT: Kind = Kind {
    name: "applicant",
    table: "applicant",
    view: "admissions.view",
    edit: "admissions.edit",
    remove: "admissions.delete",
};

/// The kinds a task can hang on, in the order they are checked.
pub(super) const KINDS: [Kind; 3] = [STUDENT, STAFF, APPLICANT];

/// The kind an address segment names (`students`, `staff`, `applicants`).
///
/// # Errors
///
/// 404 when it is not one that carries activity.
pub fn kind_of_segment(segment: &str) -> Result<Kind, ApiError> {
    match segment {
        "students" => Ok(STUDENT),
        "staff" => Ok(STAFF),
        "applicants" => Ok(APPLICANT),
        _ => Err(ApiError::not_found("That kind of record has no activity.")),
    }
}

/// The kind a stored `target_type` names.
#[must_use]
pub(super) fn kind_of_stored(name: &str) -> Option<Kind> {
    KINDS.into_iter().find(|kind| kind.name == name)
}

/// A record of this institution.
#[derive(Debug, Clone)]
pub struct Target {
    /// Its kind.
    pub kind: Kind,
    /// Its id.
    pub id: String,
}

/// Whether the person may change or remove something attached to a record: whoever added it, or
/// whoever may delete such records.
#[must_use]
pub fn can_change(access: &Access, author: Option<&str>, kind: Kind) -> bool {
    author == Some(access.member_id.as_str()) || can(&access.role, kind.remove)
}

/// Refuses a change by someone who neither added the thing nor may delete such records.
///
/// # Errors
///
/// 403.
pub(super) fn require_change(
    access: &Access,
    author: Option<&str>,
    kind: Kind,
) -> Result<(), AppError> {
    if can_change(access, author, kind) {
        Ok(())
    } else {
        Err(ApiError::Forbidden(
            "Only the person who added this, or an administrator, can change it.".to_owned(),
        )
        .into())
    }
}

/// Whether a route reads what is attached to a record or changes it.
pub trait Mode: Send + Sync + 'static {
    /// Whether the route needs the kind's `edit` rather than its `view`.
    const EDIT: bool;
}

/// A route that reads.
pub struct View;
impl Mode for View {
    const EDIT: bool = false;
}

/// A route that changes.
pub struct Edit;
impl Mode for Edit {
    const EDIT: bool = true;
}

/// The caller and the record they are working on, once both are known to be right.
#[derive(Debug, Clone)]
pub struct Record<M> {
    /// The caller.
    pub access: Access,
    /// The record.
    pub target: Target,
    mode: PhantomData<M>,
}

impl<M> std::ops::Deref for Record<M> {
    type Target = Access;

    fn deref(&self) -> &Access {
        &self.access
    }
}

impl<M: Mode> FromRequestParts<AppState> for Record<M> {
    type Rejection = AppError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let Path(named) = Path::<HashMap<String, String>>::from_request_parts(parts, state)
            .await
            .map_err(|_| ApiError::not_found("That record was not found."))?;
        let segment = named.get("target").map_or("", String::as_str);
        let id = named.get("id").map_or("", String::as_str);
        let kind = kind_of_segment(segment)?;
        let permission = if M::EDIT { kind.edit } else { kind.view };
        let access = resolve(state, parts, &[permission]).await?;
        let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
        let found: Option<i32> = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
            "select 1 from {} where id = $1 and workspace_id = $2",
            kind.table
        )))
        .bind(id)
        .bind(&access.workspace_id)
        .fetch_optional(tx.conn())
        .await?;
        found.ok_or_else(|| ApiError::not_found("That record was not found."))?;
        Ok(Self {
            access,
            target: Target {
                kind,
                id: id.to_owned(),
            },
            mode: PhantomData,
        })
    }
}
