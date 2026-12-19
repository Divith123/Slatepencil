//! What a parent sees: the shapes of the portal's answers, and the reads they share.

use domain_core::names::full_name;
use serde::Serialize;
use sqlx::{FromRow, PgConnection};
use utoipa::ToSchema;

use crate::{
    error::AppError,
    extract::kinds::{Child, Parent},
};
use api_contract::ApiError;

/// A student a parent may see, with how the parent is related to them.
#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct PortalChild {
    /// The student.
    pub id: String,
    /// Their name.
    pub name: String,
    /// Their admission number, if any.
    pub admission_number: Option<String>,
    /// Their class, if any.
    pub class_name: Option<String>,
    /// Their section, if any.
    pub section_name: Option<String>,
    /// How the guardian record relates them to the parent.
    pub relation: String,
}

impl From<&Child> for PortalChild {
    fn from(child: &Child) -> Self {
        Self {
            id: child.id.clone(),
            name: full_name(&child.first_name, Some(&child.last_name)),
            admission_number: child.admission_number.clone(),
            class_name: child.class_name.clone(),
            section_name: child.section_name.clone(),
            relation: child.relation.clone(),
        }
    }
}

/// `{ "child": … }`.
#[derive(Debug, Serialize, ToSchema)]
pub struct PortalChildEnvelope {
    /// The child.
    pub child: PortalChild,
}

/// The institution, as the portal frames every page with it.
#[derive(Debug, Clone, Serialize, ToSchema, FromRow)]
pub struct PortalSchool {
    /// Its name.
    pub name: String,
    /// Its logo.
    pub logo: Option<String>,
    /// Its phone number.
    pub phone: String,
    /// Its contact email.
    pub email: String,
    /// Its address on one line.
    pub address: String,
    /// Its currency.
    pub currency: String,
    /// Its time zone.
    pub timezone: String,
}

/// Who is signed in, their school and their children.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct PortalMe {
    /// The parent's name.
    pub parent_name: String,
    /// The school.
    pub school: PortalSchool,
    /// Their children.
    pub children: Vec<PortalChild>,
}

/// A notice addressed to guardians.
#[allow(clippy::struct_excessive_bools)] // the legacy's wire shape
#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct PortalNotice {
    /// The notice.
    pub id: String,
    /// Its heading.
    pub title: String,
    /// Its message.
    pub body: String,
    /// Listed above the rest.
    pub pinned: bool,
    /// The day it was published, on the school's calendar.
    pub published_on: String,
    /// The last day it is shown.
    pub expires_on: Option<String>,
    /// Who wrote it.
    pub posted_by: String,
    /// The school asks every reader to confirm it.
    pub require_acknowledgement: bool,
    /// The viewer confirmed the words as they are now.
    pub acknowledged: bool,
    /// The viewer confirmed an earlier version; the words have changed since.
    pub acknowledged_earlier: bool,
}

/// A page of notices for a parent.
#[derive(Debug, Serialize, ToSchema)]
pub struct PortalNoticeList {
    /// Pinned first, then newest first.
    pub notices: Vec<PortalNotice>,
    /// How many are addressed to the parent in all.
    pub total: i64,
}

/// This month's attendance of a child so far.
#[derive(Debug, Serialize, ToSchema)]
pub struct PortalCardAttendance {
    /// The share of marked days they were there; null before any mark.
    pub percent: Option<i64>,
    /// Days marked.
    pub marked: i64,
    /// Days absent.
    pub absent: i64,
}

/// What a child owes.
#[derive(Debug, Serialize, ToSchema)]
pub struct PortalCardFees {
    /// Everything still owed (minor units).
    pub owed: i64,
    /// Of which past its due day.
    pub overdue: i64,
}

/// A child on the overview.
#[derive(Debug, Serialize, ToSchema)]
pub struct PortalChildCard {
    /// The child.
    #[serde(flatten)]
    pub child: PortalChild,
    /// This month so far.
    pub attendance: PortalCardAttendance,
    /// What is owed.
    pub fees: PortalCardFees,
}

/// The parent's children, this month and the latest notices.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct PortalOverview {
    /// The parent's name.
    pub parent_name: String,
    /// The school.
    pub school: PortalSchool,
    /// Today at the school.
    pub today: String,
    /// The children.
    pub children: Vec<PortalChildCard>,
    /// The latest notices.
    pub notices: Vec<PortalNotice>,
}

/// The school as the portal shows it.
pub(super) async fn school(
    conn: &mut PgConnection,
    workspace: &str,
) -> Result<PortalSchool, AppError> {
    sqlx::query_as(
        "select name, branding ->> 'institutionLogo' as logo, phone, contact_email as email,
                concat_ws(', ', nullif(address, ''), nullif(city, ''), nullif(state, ''), nullif(pin_code, '')) as address,
                currency, timezone
           from workspace where id = $1",
    )
    .bind(workspace)
    .fetch_optional(conn)
    .await?
    .ok_or_else(|| ApiError::not_found("Your {institution} was not found.").into())
}

/// One of the parent's own children, as the portal names them.
pub(super) fn own(parent: &Parent, student: &str) -> Result<PortalChild, ApiError> {
    parent.own_child(student).map(PortalChild::from)
}
