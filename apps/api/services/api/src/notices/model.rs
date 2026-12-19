//! What a notice looks like to the person asking, and the reads every notice route shares.

use std::collections::HashMap;

use api_contract::ApiError;
use domain_institution::notices::{
    ReachCounts, ReceiptFacts, ReceiptState, reach_of, receipt_state, status_of,
};
use serde::Serialize;
use sqlx::{FromRow, PgConnection};
use utoipa::ToSchema;

use crate::{error::AppError, extract::access::Access};

/// `YYYY-MM-DD"T"HH24:MI:SS.MS"Z"`, how the legacy printed a timestamp (`toISOString`).
pub(super) const ISO: &str = r#"'YYYY-MM-DD"T"HH24:MI:SS.MS"Z"'"#;

pub(super) const GONE: &str = "That {notice} was not found.";

/// A SQL fragment: the institution's time zone, or UTC when the stored name is not one PostgreSQL
/// knows (the legacy fell back the same way). For selects over `workspace w`.
pub(super) const LOCAL_ZONE: &str = "case when exists (select 1 from pg_timezone_names z where z.name = w.timezone) then w.timezone else 'UTC' end";

/// A class a notice is for.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct NoticeClass {
    /// The class.
    pub id: String,
    /// Its name.
    pub name: String,
}

/// A notice as the web and mobile apps render it.
#[allow(clippy::struct_excessive_bools)] // the legacy's wire shape
#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct Notice {
    /// The notice.
    pub id: String,
    /// Its heading.
    pub title: String,
    /// Its message.
    pub body: String,
    /// `staff`, `guardians` or `all`.
    pub audience: String,
    /// For every class, whatever classes exist.
    pub all_classes: bool,
    /// The classes it is for when it is not for all of them.
    pub classes: Vec<NoticeClass>,
    /// Listed above the rest.
    pub pinned: bool,
    /// `draft`, `published` or `expired`.
    pub status: &'static str,
    /// When it was published (UTC, ISO 8601), or null while it is a draft.
    pub published_at: Option<String>,
    /// The day it was published on the institution's calendar.
    pub published_on: Option<String>,
    /// The last day it is shown, or null for no end.
    pub expires_on: Option<String>,
    /// The member who wrote it, if they are still a member.
    pub created_by_id: Option<String>,
    /// Who wrote it.
    pub created_by_name: String,
    /// How many people it is addressed to.
    pub reach: i64,
    /// Whether the person asking may change or remove it.
    pub can_manage: bool,
    /// Whether every reader is asked to confirm they have read it.
    pub require_acknowledgement: bool,
    /// Counts up each time a published notice's title or message changes.
    pub revision: i32,
    /// Whether the viewer is among those asked to confirm it, and has not yet.
    pub asks_me: bool,
    /// When the viewer confirmed the current words, if they did.
    pub acknowledged_at: Option<String>,
}

/// `{ "notice": … }`.
#[derive(Debug, Serialize, ToSchema)]
pub struct NoticeEnvelope {
    /// The notice.
    pub notice: Notice,
}

/// A page of notices.
#[derive(Debug, Serialize, ToSchema)]
pub struct NoticeList {
    /// The notices on this page.
    pub notices: Vec<Notice>,
    /// How many match in all.
    pub total: i64,
}

/// The columns of a notice as the routes read it; `zone` is the SQL for the institution's time
/// zone (a parameter or [`LOCAL_ZONE`]).
pub(super) fn columns(zone: &str) -> String {
    format!(
        "n.id, n.title, n.body, n.audience, n.all_classes, n.pinned, n.require_acknowledgement,
         n.revision, n.created_by_id, n.created_by_name, n.expires_on::text as expires_on,
         to_char(n.published_at, {ISO}) as published_at,
         to_char(n.reminded_at, {ISO}) as reminded_at,
         case when n.published_at is null then null
              else (((n.published_at at time zone 'UTC') at time zone {zone})::date)::text end as published_on"
    )
}

/// A notice as stored.
#[derive(Debug, FromRow)]
pub(super) struct Row {
    pub(super) id: String,
    pub(super) title: String,
    pub(super) body: String,
    pub(super) audience: String,
    pub(super) all_classes: bool,
    pub(super) pinned: bool,
    pub(super) require_acknowledgement: bool,
    pub(super) revision: i32,
    pub(super) created_by_id: Option<String>,
    pub(super) created_by_name: String,
    pub(super) expires_on: Option<String>,
    pub(super) published_at: Option<String>,
    pub(super) reminded_at: Option<String>,
    pub(super) published_on: Option<String>,
}

#[derive(FromRow)]
struct Target {
    notice_id: String,
    id: String,
    name: String,
}

/// What is kept of one person's reading of a notice.
#[derive(Debug, FromRow)]
pub(super) struct Receipt {
    pub(super) notice_id: String,
    pub(super) user_id: String,
    pub(super) user_name: String,
    pub(super) kind: String,
    pub(super) read_at: Option<String>,
    pub(super) acknowledged_at: Option<String>,
    pub(super) acknowledged_revision: Option<i32>,
}

fn receipt_columns() -> String {
    format!(
        "notice_id, user_id, user_name, kind, to_char(read_at, {ISO}) as read_at,
         to_char(acknowledged_at, {ISO}) as acknowledged_at, acknowledged_revision"
    )
}

/// Whoever may delete notices reads and changes every one of them.
pub(super) fn may_manage_all(access: &Access) -> bool {
    authz::roles::can(&access.role, "communication.delete")
}

/// The institution's time zone name (UTC when unknown) and today's date in it.
pub(super) async fn clock(
    conn: &mut PgConnection,
    workspace: &str,
) -> Result<(String, String), AppError> {
    let row: Option<(String, String)> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select {LOCAL_ZONE}, (now() at time zone {LOCAL_ZONE})::date::text from workspace w where w.id = $1"
    )))
    .bind(workspace)
    .fetch_optional(conn)
    .await?;
    row.ok_or_else(|| ApiError::not_found(GONE).into())
}

async fn counts(conn: &mut PgConnection, workspace: &str) -> Result<ReachCounts, sqlx::Error> {
    let members: i64 = sqlx::query_scalar(
        "select count(*) from workspace_member where workspace_id = $1 and role <> 'guardian'",
    )
    .bind(workspace)
    .fetch_one(&mut *conn)
    .await?;
    let per_class: Vec<(Option<String>, i64)> = sqlx::query_as(
        "select s.class_id, count(g.id) from guardian g join student s on s.id = g.student_id
          where s.workspace_id = $1 and s.status = 'active' group by s.class_id",
    )
    .bind(workspace)
    .fetch_all(conn)
    .await?;
    let mut guardians_by_class = HashMap::new();
    let mut guardians = 0;
    for (class, count) in per_class {
        guardians += count;
        if let Some(class) = class {
            guardians_by_class.insert(class, count);
        }
    }
    Ok(ReachCounts {
        members,
        guardians,
        guardians_by_class,
    })
}

/// The rows as the person asking sees them on `today`.
pub(super) async fn present(
    conn: &mut PgConnection,
    access: &Access,
    rows: Vec<Row>,
    today: &str,
) -> Result<Vec<Notice>, AppError> {
    if rows.is_empty() {
        return Ok(Vec::new());
    }
    let ids: Vec<&str> = rows.iter().map(|r| r.id.as_str()).collect();
    let targets: Vec<Target> = sqlx::query_as(
        "select nc.notice_id, c.id, c.name from notice_class nc
           join school_class c on c.id = nc.class_id
          where nc.notice_id = any($1) and c.workspace_id = $2
          order by c.position, c.name",
    )
    .bind(&ids)
    .bind(&access.workspace_id)
    .fetch_all(&mut *conn)
    .await?;
    let counts = counts(conn, &access.workspace_id).await?;
    let mine: Vec<Receipt> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select {} from notice_receipt where user_id = $1 and notice_id = any($2)",
        receipt_columns()
    )))
    .bind(&access.user.id)
    .bind(&ids)
    .fetch_all(conn)
    .await?;
    let mine: HashMap<&str, &Receipt> = mine.iter().map(|m| (m.notice_id.as_str(), m)).collect();
    let manages_all = may_manage_all(access);
    Ok(rows
        .into_iter()
        .map(|row| {
            let classes: Vec<NoticeClass> = targets
                .iter()
                .filter(|t| t.notice_id == row.id)
                .map(|t| NoticeClass {
                    id: t.id.clone(),
                    name: t.name.clone(),
                })
                .collect();
            let class_ids: Vec<&str> = classes.iter().map(|c| c.id.as_str()).collect();
            let receipt = mine.get(row.id.as_str());
            let confirmed =
                receipt.is_some_and(|r| r.acknowledged_revision.unwrap_or(0) >= row.revision);
            let status = status_of(row.published_at.is_some(), row.expires_on.as_deref(), today);
            Notice {
                reach: reach_of(&row.audience, row.all_classes, &class_ids, &counts),
                can_manage: manages_all || row.created_by_id.as_deref() == Some(&access.member_id),
                asks_me: row.require_acknowledgement
                    && status.as_str() == "published"
                    && row.audience != "guardians"
                    && !confirmed,
                acknowledged_at: receipt
                    .filter(|_| confirmed)
                    .and_then(|r| r.acknowledged_at.clone()),
                status: status.as_str(),
                classes,
                id: row.id,
                title: row.title,
                body: row.body,
                audience: row.audience,
                all_classes: row.all_classes,
                pinned: row.pinned,
                published_at: row.published_at,
                published_on: row.published_on,
                expires_on: row.expires_on,
                created_by_id: row.created_by_id,
                created_by_name: row.created_by_name,
                require_acknowledgement: row.require_acknowledgement,
                revision: row.revision,
            }
        })
        .collect())
}

/// A notice the caller may see: published, or their own, or any when they may delete notices.
pub(super) async fn get(
    conn: &mut PgConnection,
    access: &Access,
    id: &str,
) -> Result<Notice, AppError> {
    let (zone, today) = clock(conn, &access.workspace_id).await?;
    let row: Option<Row> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select {} from notice n
          where n.id = $1 and n.workspace_id = $2
            and ($3 or n.published_at is not null or n.created_by_id = $4)",
        columns("$5")
    )))
    .bind(id)
    .bind(&access.workspace_id)
    .bind(may_manage_all(access))
    .bind(&access.member_id)
    .bind(&zone)
    .fetch_optional(&mut *conn)
    .await?;
    let row = row.ok_or_else(|| ApiError::not_found(GONE))?;
    present(conn, access, vec![row], &today)
        .await?
        .into_iter()
        .next()
        .ok_or_else(|| ApiError::not_found(GONE).into())
}

/// Whether the caller may change this notice, or a 403 saying who may.
pub(super) fn require_manage(notice: &Notice) -> Result<(), ApiError> {
    if notice.can_manage {
        Ok(())
    } else {
        Err(ApiError::Forbidden(
            "Only its author or an administrator can change this {notice}.".to_owned(),
        ))
    }
}

/// Where a reader stands, from the columns of their receipt.
pub(super) fn state_of(receipt: Option<&Receipt>, revision: i32, asks: bool) -> ReceiptState {
    receipt_state(
        receipt.map(|r| ReceiptFacts {
            opened: r.read_at.is_some(),
            confirmed: r.acknowledged_at.is_some(),
            acknowledged_revision: r.acknowledged_revision,
        }),
        revision,
        asks,
    )
}

/// Every receipt a notice has.
pub(super) async fn receipts_of(
    conn: &mut PgConnection,
    notice: &str,
) -> Result<Vec<Receipt>, sqlx::Error> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select {} from notice_receipt where notice_id = $1",
        receipt_columns()
    )))
    .bind(notice)
    .fetch_all(conn)
    .await
}
