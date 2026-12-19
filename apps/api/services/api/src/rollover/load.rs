//! What a rollover is planned from: the years, the classes with their sections and places, and the
//! students on the register who sit in a class.

use api_contract::ApiError;
use domain_academic::rollover::{ClassInfo, SectionInfo, Sitter, State, in_order};
use domain_core::{names::full_name, text::escape_braces};
use serde::Serialize;
use sqlx::{FromRow, PgConnection};
use std::collections::HashMap;
use utoipa::ToSchema;

use crate::error::AppError;

/// A year as the rollover names it.
#[derive(Debug, Clone, Serialize, ToSchema, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct YearRef {
    /// The year.
    pub id: String,
    /// Its name.
    pub name: String,
    /// First day, `YYYY-MM-DD`.
    pub start_date: String,
    /// Last day, `YYYY-MM-DD`.
    pub end_date: String,
}

/// An academic year with where it stands.
#[derive(Debug, Clone, FromRow)]
pub(super) struct YearRow {
    pub(super) id: String,
    pub(super) name: String,
    pub(super) start_date: String,
    pub(super) end_date: String,
    pub(super) status: String,
}

impl YearRow {
    pub(super) fn reference(&self) -> YearRef {
        YearRef {
            id: self.id.clone(),
            name: self.name.clone(),
            start_date: self.start_date.clone(),
            end_date: self.end_date.clone(),
        }
    }
}

/// The years of the institution, the soonest to start first.
pub(super) async fn years(
    conn: &mut PgConnection,
    workspace_id: &str,
) -> Result<Vec<YearRow>, sqlx::Error> {
    sqlx::query_as(
        "select id, name, start_date::text as start_date, end_date::text as end_date, status
           from academic_year where workspace_id = $1 order by start_date, id",
    )
    .bind(workspace_id)
    .fetch_all(conn)
    .await
}

/// The institution's kind: `school`, `college`, ...
pub(super) async fn institution_of(
    conn: &mut PgConnection,
    workspace_id: &str,
) -> Result<String, sqlx::Error> {
    sqlx::query_scalar("select type from workspace where id = $1")
        .bind(workspace_id)
        .fetch_one(conn)
        .await
}

/// The classes with their sections, in the order students climb them.
pub(super) async fn classes(
    conn: &mut PgConnection,
    workspace_id: &str,
) -> Result<Vec<ClassInfo>, sqlx::Error> {
    let classes: Vec<(String, String, i32)> = sqlx::query_as(
        "select id, name, position from school_class where workspace_id = $1 order by created_at, id",
    )
    .bind(workspace_id)
    .fetch_all(&mut *conn)
    .await?;
    let sections: Vec<(String, String, String)> = sqlx::query_as(
        "select s.id, s.class_id, s.name from class_section s join school_class c on c.id = s.class_id
          where c.workspace_id = $1 order by s.created_at, s.id",
    )
    .bind(workspace_id)
    .fetch_all(conn)
    .await?;
    let found: Vec<ClassInfo> = classes
        .into_iter()
        .map(|(id, name, position)| ClassInfo {
            sections: sections
                .iter()
                .filter(|(_, class, _)| *class == id)
                .map(|(section, _, name)| SectionInfo {
                    id: section.clone(),
                    name: name.clone(),
                })
                .collect(),
            id,
            name,
            position: i64::from(position),
        })
        .collect();
    Ok(in_order(&found))
}

/// The places each section has, by section id; sections without a limit are left out.
pub(super) async fn capacities(
    conn: &mut PgConnection,
    workspace_id: &str,
) -> Result<HashMap<String, i64>, sqlx::Error> {
    let rows: Vec<(String, Option<i32>)> = sqlx::query_as(
        "select s.id, s.capacity from class_section s join school_class c on c.id = s.class_id
          where c.workspace_id = $1",
    )
    .bind(workspace_id)
    .fetch_all(conn)
    .await?;
    Ok(rows
        .into_iter()
        .filter_map(|(id, capacity)| capacity.map(|c| (id, i64::from(c))))
        .collect())
}

/// The students on the register now who sit in a class, by id. With `lock` they are held until the
/// transaction ends (in their own statement, then read), so no one moves while the plan is carried out.
pub(super) async fn sitters(
    conn: &mut PgConnection,
    workspace_id: &str,
    lock: bool,
) -> Result<Vec<Sitter>, sqlx::Error> {
    if lock {
        sqlx::query_scalar::<_, String>(
            "select id from student where workspace_id = $1 and status = 'active' and class_id is not null
              order by id for update",
        )
        .bind(workspace_id)
        .fetch_all(&mut *conn)
        .await?;
    }
    let rows: Vec<(String, String, String, String, Option<String>)> = sqlx::query_as(
        "select id, first_name, last_name, class_id, section_id from student
          where workspace_id = $1 and status = 'active' and class_id is not null order by id",
    )
    .bind(workspace_id)
    .fetch_all(conn)
    .await?;
    Ok(rows
        .into_iter()
        .map(|(id, first, last, class_id, section_id)| Sitter {
            id,
            name: full_name(&first, Some(&last)),
            class_id,
            section_id,
        })
        .collect())
}

/// Everything a plan is checked against, with the year being started and the year being ended.
pub(super) struct Loaded {
    pub(super) current: Option<YearRow>,
    pub(super) target: YearRow,
    pub(super) state: State,
}

/// Reads what the plan is checked against. With `lock` the years and the students are held.
pub(super) async fn load(
    conn: &mut PgConnection,
    workspace_id: &str,
    to_year_id: Option<&str>,
    lock: bool,
) -> Result<Loaded, AppError> {
    let Some(to_year_id) = to_year_id else {
        return Err(ApiError::invalid("Choose the year to start.").into());
    };
    if lock {
        sqlx::query_scalar::<_, String>(
            "select id from academic_year where workspace_id = $1 order by id for update",
        )
        .bind(workspace_id)
        .fetch_all(&mut *conn)
        .await?;
    }
    let all = years(conn, workspace_id).await?;
    let target = all
        .iter()
        .find(|year| year.id == to_year_id)
        .cloned()
        .ok_or_else(|| ApiError::not_found("That {academicYear} was not found."))?;
    if target.status != "upcoming" {
        return Err(ApiError::conflict(
            "year-not-upcoming",
            format!(
                "{} is not an upcoming year, so it cannot be started.",
                escape_braces(&target.name)
            ),
        )
        .into());
    }
    let current = all.iter().find(|year| year.status == "current").cloned();
    if let Some(running) = &current
        && target.start_date < running.start_date
    {
        return Err(ApiError::conflict(
            "year-starts-before",
            format!(
                "{} starts before {}, which is running.",
                escape_braces(&target.name),
                escape_braces(&running.name)
            ),
        )
        .into());
    }
    let state = State {
        classes: classes(conn, workspace_id).await?,
        capacities: capacities(conn, workspace_id).await?,
        sitters: sitters(conn, workspace_id, lock).await?,
    };
    Ok(Loaded {
        current,
        target,
        state,
    })
}
