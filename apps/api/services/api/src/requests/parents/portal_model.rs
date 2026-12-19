//! A request as the parent who raised it sees it. A parent sees only the requests they raised, and on them only
//! what is meant for them: no staff notes and no names of who handles it inside the school.

use api_contract::ApiError;
use domain_core::names::full_name;
use domain_operations::requests::is_open;
use serde::Serialize;
use sqlx::{FromRow, PgConnection};
use utoipa::ToSchema;

use crate::requests::{model::ISO, model::Update};
use crate::{error::AppError, extract::kinds::Parent};

/// The student a request is about.
#[derive(Debug, Serialize, ToSchema)]
pub struct PortalStudent {
    /// The student.
    pub id: String,
    /// Their name.
    pub name: String,
}

/// A certificate issued for a request and still standing.
#[derive(Debug, Serialize, ToSchema)]
pub struct PortalCertificate {
    /// Its number.
    pub number: String,
    /// The code anyone can check it by.
    pub code: String,
}

/// A request as the parent who raised it sees it.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct PortalRequest {
    /// The request.
    pub id: String,
    /// Its number in the institution.
    pub number: i32,
    /// Its type.
    pub r#type: String,
    /// What it is about.
    pub subject: String,
    /// The details.
    pub details: String,
    /// Its state.
    pub status: String,
    /// The child it is about.
    pub student: Option<PortalStudent>,
    /// The first day of a leave.
    pub from_date: Option<String>,
    /// The last day of a leave.
    pub to_date: Option<String>,
    /// The day it is due.
    pub due_on: String,
    /// What was decided and why.
    pub decision_note: String,
    /// When it was raised.
    pub created_at: String,
    /// Its timeline without staff notes.
    pub updates: Vec<Update>,
    /// Certificates issued for it.
    pub certificates: Vec<PortalCertificate>,
    /// Whether it is still open.
    pub can_withdraw: bool,
}

/// `{ "requests": [ … ] }`.
#[derive(Debug, Serialize, ToSchema)]
pub struct PortalRequestList {
    /// The parent's requests, newest first.
    pub requests: Vec<PortalRequest>,
}

/// `{ "request": … }`.
#[derive(Debug, Serialize, ToSchema)]
pub struct PortalRequestEnvelope {
    /// The request.
    pub request: PortalRequest,
}

#[derive(FromRow)]
pub(in crate::requests) struct Row {
    pub(in crate::requests) id: String,
    pub(in crate::requests) number: i32,
    pub(in crate::requests) r#type: String,
    pub(in crate::requests) subject: String,
    pub(in crate::requests) details: String,
    pub(in crate::requests) status: String,
    pub(in crate::requests) student_id: Option<String>,
    pub(in crate::requests) from_date: Option<String>,
    pub(in crate::requests) to_date: Option<String>,
    pub(in crate::requests) due_on: String,
    pub(in crate::requests) decision_note: String,
    pub(in crate::requests) created_at: String,
    pub(in crate::requests) raised_by_name: String,
}

const COLUMNS: &str = "service_request.id, service_request.number, service_request.type,
    service_request.subject, service_request.details, service_request.status,
    service_request.student_id, service_request.from_date::text as from_date,
    service_request.to_date::text as to_date, service_request.due_on::text as due_on,
    service_request.decision_note, service_request.raised_by_name,
    to_char(service_request.created_at, {ISO}) as created_at";

pub(in crate::requests) const OWN: &str =
    "service_request.workspace_id = $1 and service_request.raised_by_kind = 'guardian'
    and service_request.raised_by_user_id = $2";

pub(in crate::requests) fn columns() -> String {
    COLUMNS.replace("{ISO}", ISO)
}

pub(in crate::requests) fn not_found() -> AppError {
    ApiError::not_found("That request was not found.").into()
}

pub(in crate::requests) async fn find(
    conn: &mut PgConnection,
    parent: &Parent,
    id: &str,
) -> Result<Row, AppError> {
    let columns = columns();
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select {columns} from service_request where {OWN} and service_request.id = $3"
    )))
    .bind(&parent.workspace_id)
    .bind(&parent.access.user.id)
    .bind(id)
    .fetch_optional(conn)
    .await?
    .ok_or_else(not_found)
}

/// The lines of the timelines a parent may read: no staff notes.
async fn updates_of(
    conn: &mut PgConnection,
    ids: &[String],
) -> Result<Vec<(String, Update)>, sqlx::Error> {
    let rows: Vec<UpdateRow> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select request_id, id, kind, body, author_kind, to_char(created_at, {ISO}) as created_at
           from service_request_update
          where request_id = any($1) and internal = false and kind in ('raised', 'comment', 'status')
          order by created_at asc, id asc"
    )))
    .bind(ids)
    .fetch_all(conn)
    .await?;
    Ok(rows
        .into_iter()
        .map(|u| {
            (
                u.request_id,
                Update {
                    id: u.id,
                    kind: u.kind,
                    body: u.body,
                    internal: false,
                    // Staff comments carry the institution's word to a parent, never the person's name.
                    author_name: if u.author_kind == "guardian" {
                        "You".to_owned()
                    } else {
                        "{Institution}".to_owned()
                    },
                    created_at: u.created_at,
                },
            )
        })
        .collect())
}

/// The certificates issued for the requests, by request: number and verification code.
async fn certificates_of(
    conn: &mut PgConnection,
    workspace: &str,
    ids: &[String],
) -> Result<Vec<(String, Option<String>, Option<String>)>, sqlx::Error> {
    sqlx::query_as(
        "select request_id, number, verification_code from certificate
          where request_id = any($1) and workspace_id = $2 and status = 'issued'
          order by issued_at asc",
    )
    .bind(ids)
    .bind(workspace)
    .fetch_all(conn)
    .await
}

pub(in crate::requests) async fn present(
    conn: &mut PgConnection,
    parent: &Parent,
    rows: Vec<Row>,
) -> Result<Vec<PortalRequest>, sqlx::Error> {
    if rows.is_empty() {
        return Ok(Vec::new());
    }
    let ids: Vec<String> = rows.iter().map(|r| r.id.clone()).collect();
    let updates = updates_of(conn, &ids).await?;
    let certificates = certificates_of(conn, &parent.workspace_id, &ids).await?;
    let names: std::collections::HashMap<&str, String> = parent
        .children
        .iter()
        .map(|c| (c.id.as_str(), full_name(&c.first_name, Some(&c.last_name))))
        .collect();
    Ok(rows
        .into_iter()
        .map(|row| PortalRequest {
            student: row.student_id.as_ref().map(|id| PortalStudent {
                name: names.get(id.as_str()).cloned().unwrap_or_default(),
                id: id.clone(),
            }),
            updates: updates
                .iter()
                .filter(|(request, _)| request == &row.id)
                .map(|(_, update)| update.clone())
                .collect(),
            certificates: certificates
                .iter()
                .filter_map(|(request, number, code)| match (number, code) {
                    (Some(number), Some(code)) if request == &row.id => Some(PortalCertificate {
                        number: number.clone(),
                        code: code.clone(),
                    }),
                    _ => None,
                })
                .collect(),
            can_withdraw: is_open(&row.status),
            id: row.id,
            number: row.number,
            r#type: row.r#type,
            subject: row.subject,
            details: row.details,
            status: row.status,
            from_date: row.from_date,
            to_date: row.to_date,
            due_on: row.due_on,
            decision_note: row.decision_note,
            created_at: row.created_at,
        })
        .collect())
}

#[derive(FromRow)]
struct UpdateRow {
    request_id: String,
    id: String,
    kind: String,
    body: String,
    author_kind: String,
    created_at: String,
}

pub(in crate::requests) async fn one(
    conn: &mut PgConnection,
    parent: &Parent,
    id: &str,
) -> Result<PortalRequest, AppError> {
    let row = find(conn, parent, id).await?;
    present(conn, parent, vec![row])
        .await?
        .pop()
        .ok_or_else(not_found)
}
