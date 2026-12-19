//! A request as the API shows it, and the reads every request route shares.

use api_contract::ApiError;
use domain_operations::requests::is_overdue;
use serde::Serialize;
use sqlx::{FromRow, PgConnection};
use utoipa::ToSchema;

use super::access::routing::{Abilities, Scope, VISIBLE, abilities_of};
use crate::{error::AppError, extract::access::Access};

/// `YYYY-MM-DD"T"HH24:MI:SS.MS"Z"`, how the legacy printed a timestamp (`toISOString`).
pub(super) const ISO: &str = r#"'YYYY-MM-DD"T"HH24:MI:SS.MS"Z"'"#;

/// The columns of a request with its student's name and class.
pub(super) fn columns() -> String {
    format!(
        "service_request.id, service_request.number, service_request.type, service_request.subject,
         service_request.details, service_request.status, service_request.priority,
         service_request.channel, service_request.student_id,
         service_request.from_date::text as from_date, service_request.to_date::text as to_date,
         service_request.raised_by_kind, service_request.raised_by_member_id,
         service_request.raised_by_name,
         service_request.assignee_id, service_request.assignee_name,
         service_request.due_on::text as due_on, service_request.escalated_at is not null as escalated,
         service_request.decided_by_name, service_request.decision_note,
         to_char(service_request.created_at, {ISO}) as created_at,
         trim(student.first_name || ' ' || student.last_name) as student_name,
         school_class.name as class_name"
    )
}

/// The tables `columns` reads from.
pub(super) const JOINS: &str = "from service_request
    left join student on student.id = service_request.student_id
    left join school_class on school_class.id = student.class_id";

/// A request as stored, with its student.
#[derive(Debug, Clone, FromRow)]
pub(super) struct RequestRow {
    pub(super) id: String,
    pub(super) number: i32,
    pub(super) r#type: String,
    pub(super) subject: String,
    pub(super) details: String,
    pub(super) status: String,
    pub(super) priority: String,
    pub(super) channel: String,
    pub(super) student_id: Option<String>,
    pub(super) from_date: Option<String>,
    pub(super) to_date: Option<String>,
    pub(super) raised_by_kind: String,
    pub(super) raised_by_member_id: Option<String>,
    pub(super) raised_by_name: String,
    pub(super) assignee_id: Option<String>,
    pub(super) assignee_name: String,
    pub(super) due_on: String,
    pub(super) escalated: bool,
    pub(super) decided_by_name: String,
    pub(super) decision_note: String,
    pub(super) created_at: String,
    pub(super) student_name: Option<String>,
    pub(super) class_name: Option<String>,
}

/// The student a request is about.
#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct RequestStudent {
    /// The student.
    pub id: String,
    /// Their name.
    pub name: String,
    /// Their class.
    pub class_name: String,
}

/// Who raised a request.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct RaisedBy {
    /// `staff` or `guardian`.
    pub kind: String,
    /// Their name.
    pub name: String,
}

/// Who is handling a request.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct Assignee {
    /// The member.
    pub id: String,
    /// Their name.
    pub name: String,
}

/// A request as staff see it.
#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct Request {
    /// The request.
    pub id: String,
    /// Its number in the institution.
    pub number: i32,
    /// `leave`, `certificate`, `fee`, `transport`, `records`, `complaint` or `other`.
    pub r#type: String,
    /// What it is about.
    pub subject: String,
    /// The details.
    pub details: String,
    /// `open`, `in-progress`, `approved`, `declined`, `resolved` or `withdrawn`.
    pub status: String,
    /// `normal` or `urgent`.
    pub priority: String,
    /// `desk`, `portal`, `phone` or `email`.
    pub channel: String,
    /// The student it is about.
    pub student: Option<RequestStudent>,
    /// The first day of a leave.
    pub from_date: Option<String>,
    /// The last day of a leave.
    pub to_date: Option<String>,
    /// Who raised it.
    pub raised_by: RaisedBy,
    /// Who is handling it.
    pub assignee: Option<Assignee>,
    /// The day it is due.
    pub due_on: String,
    /// Open and past its due day.
    pub overdue: bool,
    /// Whether it was escalated.
    pub escalated: bool,
    /// Who decided it.
    pub decided_by_name: String,
    /// What they said.
    pub decision_note: String,
    /// When it was raised.
    pub created_at: String,
    /// What the caller may do with it.
    pub can: Abilities,
}

/// One line of a request's timeline.
#[derive(Debug, Clone, Serialize, ToSchema, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct Update {
    /// The line.
    pub id: String,
    /// `raised`, `comment`, `status`, `assigned` or `escalated`.
    pub kind: String,
    /// What it says.
    pub body: String,
    /// A note between staff.
    pub internal: bool,
    /// Who wrote it.
    pub author_name: String,
    /// When.
    pub created_at: String,
}

/// A certificate prepared for a request.
#[derive(Debug, Clone, Serialize, ToSchema, FromRow)]
pub struct CertificateRef {
    /// The certificate.
    pub id: String,
    /// Its number once issued.
    pub number: Option<String>,
    /// `draft`, `issued` or `revoked`.
    pub status: String,
}

/// A request with its timeline.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct RequestDetail {
    /// The request.
    #[serde(flatten)]
    pub request: Request,
    /// Its timeline, oldest first.
    pub updates: Vec<Update>,
    /// Certificates prepared for it, for a request for a certificate.
    pub certificates: Vec<CertificateRef>,
}

/// `{ "request": … }`.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct RequestEnvelope {
    /// The request with its timeline.
    pub request: RequestDetail,
}

impl RequestRow {
    /// The request as the caller sees it on `today`.
    pub(super) fn present(&self, access: &Access, today: &str) -> Request {
        Request {
            student: self.student_id.as_ref().map(|id| RequestStudent {
                id: id.clone(),
                name: self.student_name.clone().unwrap_or_default(),
                class_name: self.class_name.clone().unwrap_or_default(),
            }),
            assignee: self.assignee_id.as_ref().map(|id| Assignee {
                id: id.clone(),
                name: self.assignee_name.clone(),
            }),
            overdue: is_overdue(&self.status, &self.due_on, today),
            can: abilities_of(
                access,
                &self.r#type,
                &self.status,
                self.assignee_id.as_deref(),
                self.raised_by_member_id.as_deref(),
            ),
            id: self.id.clone(),
            number: self.number,
            r#type: self.r#type.clone(),
            subject: self.subject.clone(),
            details: self.details.clone(),
            status: self.status.clone(),
            priority: self.priority.clone(),
            channel: self.channel.clone(),
            from_date: self.from_date.clone(),
            to_date: self.to_date.clone(),
            raised_by: RaisedBy {
                kind: self.raised_by_kind.clone(),
                name: self.raised_by_name.clone(),
            },
            due_on: self.due_on.clone(),
            escalated: self.escalated,
            decided_by_name: self.decided_by_name.clone(),
            decision_note: self.decision_note.clone(),
            created_at: self.created_at.clone(),
        }
    }
}

/// "That request was not found."
pub(super) fn missing() -> AppError {
    ApiError::not_found("That request was not found.").into()
}

/// A request this person may see, with its student, or a 404 that does not say whether it exists.
pub(super) async fn find(
    conn: &mut PgConnection,
    access: &Access,
    id: &str,
) -> Result<RequestRow, AppError> {
    let scope = Scope::of(access);
    let columns = columns();
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select {columns} {JOINS} where service_request.id = $6 and {VISIBLE}"
    )))
    .bind(&scope.workspace)
    .bind(&scope.readable)
    .bind(&scope.member)
    .bind(&scope.decided)
    .bind(scope.oversees)
    .bind(id)
    .fetch_optional(conn)
    .await?
    .ok_or_else(missing)
}

/// Holds a request of this institution for this transaction, or a 404.
pub(super) async fn lock(
    conn: &mut PgConnection,
    workspace: &str,
    id: &str,
) -> Result<(), AppError> {
    sqlx::query("select 1 from service_request where id = $1 and workspace_id = $2 for update")
        .bind(id)
        .bind(workspace)
        .fetch_optional(conn)
        .await?
        .ok_or_else(missing)?;
    Ok(())
}

/// One request with its timeline and certificates, as the caller may see it.
pub(super) async fn detail(
    conn: &mut PgConnection,
    access: &Access,
    id: &str,
    today: &str,
) -> Result<RequestDetail, AppError> {
    let row = find(conn, access, id).await?;
    let updates: Vec<Update> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select id, kind, body, internal, author_name, to_char(created_at, {ISO}) as created_at
           from service_request_update where request_id = $1 order by created_at asc, id asc"
    )))
    .bind(id)
    .fetch_all(&mut *conn)
    .await?;
    let certificates: Vec<CertificateRef> = sqlx::query_as(
        "select id, number, status from certificate
          where request_id = $1 and workspace_id = $2 order by created_at asc",
    )
    .bind(id)
    .bind(&access.workspace_id)
    .fetch_all(&mut *conn)
    .await?;
    Ok(RequestDetail {
        request: row.present(access, today),
        updates,
        certificates,
    })
}
