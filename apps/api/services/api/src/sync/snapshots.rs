//! What each view holds: the queries behind `bootstrap`, a page at a time.

use serde_json::{Value, json};
use sqlx::{FromRow, PgConnection};

use super::views::{PAGE, SyncItem};
use crate::{extract::kinds::Parent, notices::TO_STAFF};

#[derive(FromRow)]
struct RosterRow {
    class_id: String,
    class_name: String,
    section_id: Option<String>,
    section_name: Option<String>,
    revision: i32,
    students: Value,
}

pub(super) async fn roster(
    conn: &mut PgConnection,
    workspace: &str,
    offset: i64,
) -> Result<Vec<SyncItem>, sqlx::Error> {
    let rows: Vec<RosterRow> = sqlx::query_as(
        "with today as (select (now() at time zone w.timezone)::date as d from workspace w where w.id = $1)
         select c.id as class_id, c.name as class_name, s.id as section_id, s.name as section_name,
                coalesce((select r.revision from attendance_register r, today
                           where r.workspace_id = c.workspace_id and r.class_id = c.id
                             and r.section_id is not distinct from s.id and r.date = today.d), 0) as revision,
                coalesce((select json_agg(json_build_object('id', st.id, 'firstName', st.first_name,
                                                            'lastName', st.last_name,
                                                            'admissionNumber', st.admission_number)
                                          order by st.first_name, st.last_name, st.id)
                            from student st
                           where st.workspace_id = c.workspace_id and st.class_id = c.id
                             and st.section_id is not distinct from s.id and st.status = 'active'),
                         '[]'::json)::jsonb as students
           from school_class c left join class_section s on s.class_id = c.id
          where c.workspace_id = $1
          order by c.position, c.name, s.name, s.id
         offset $2 limit $3",
    )
    .bind(workspace)
    .bind(offset)
    .bind(PAGE + 1)
    .fetch_all(conn)
    .await?;
    Ok(rows
        .into_iter()
        .map(|r| SyncItem {
            resource_type: "roster".to_owned(),
            resource_id: format!("{}:{}", r.class_id, r.section_id.as_deref().unwrap_or("-")),
            revision: i64::from(r.revision),
            payload: json!({
                "classId": r.class_id, "className": r.class_name,
                "sectionId": r.section_id, "sectionName": r.section_name,
                "students": r.students,
            }),
        })
        .collect())
}

#[derive(FromRow)]
struct NoticeRow {
    id: String,
    title: String,
    body: String,
    revision: i32,
    require_acknowledgement: bool,
    expires_on: Option<time::Date>,
}

pub(super) async fn notices(
    conn: &mut PgConnection,
    workspace: &str,
    offset: i64,
) -> Result<Vec<SyncItem>, sqlx::Error> {
    let sql = format!(
        "select n.id, n.title, n.body, n.revision, n.require_acknowledgement, n.expires_on from notice n
          where {TO_STAFF} order by n.published_at desc, n.id offset $3 limit $4"
    );
    let rows: Vec<NoticeRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(workspace)
        .bind(time::OffsetDateTime::now_utc().date())
        .bind(offset)
        .bind(PAGE + 1)
        .fetch_all(conn)
        .await?;
    Ok(rows
        .into_iter()
        .map(|n| SyncItem {
            resource_type: "notice".to_owned(),
            resource_id: n.id,
            revision: i64::from(n.revision),
            payload: json!({
                "title": n.title, "body": n.body,
                "requireAcknowledgement": n.require_acknowledgement,
                "expiresOn": n.expires_on.map(|d| d.to_string()),
            }),
        })
        .collect())
}

pub(super) fn children(parent: &Parent, offset: i64) -> Vec<SyncItem> {
    let skip = usize::try_from(offset).unwrap_or(usize::MAX);
    parent
        .children
        .iter()
        .skip(skip)
        .take(usize::try_from(PAGE + 1).unwrap_or(0))
        .map(|c| SyncItem {
            resource_type: "child".to_owned(),
            resource_id: c.id.clone(),
            revision: 0,
            payload: json!({
                "firstName": c.first_name, "lastName": c.last_name,
                "admissionNumber": c.admission_number, "className": c.class_name,
                "sectionName": c.section_name, "status": c.status, "relation": c.relation,
            }),
        })
        .collect()
}
