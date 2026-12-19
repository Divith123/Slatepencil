//! What the forms routes return, and the reads they share.

use std::collections::HashMap;

use api_contract::ApiError;
use domain_operations::forms::{FormInput, FormKind, Question};
use serde::Serialize;
use sqlx::{FromRow, PgConnection};
use utoipa::ToSchema;

use crate::{error::AppError, extract::access::Access};

/// `YYYY-MM-DD"T"HH24:MI:SS.MS"Z"`, how the legacy printed a timestamp (`toISOString`).
pub(super) const ISO: &str = r#"'YYYY-MM-DD"T"HH24:MI:SS.MS"Z"'"#;

/// The words that say who may do what to a form.
pub(super) const NOT_YOURS: &str =
    "Only whoever wrote this form, or someone it names to read the answers, can do that.";

/// The columns of a form.
pub(super) fn columns() -> String {
    format!(
        "form.id, form.name, form.description, form.kind, form.status, form.purpose, form.anonymous,
         form.allow_change, form.consent_text, form.retention_days, form.closes_on::text as closes_on,
         form.questions, form.all_classes, form.version, form.consent_version,
         form.unpublished_changes, to_char(form.published_at, {ISO}) as published_at,
         to_char(form.closed_at, {ISO}) as closed_at, form.created_by_id, form.created_by_name,
         to_char(form.updated_at, {ISO}) as updated_at"
    )
}

/// A form as stored.
#[derive(Debug, Clone, FromRow)]
#[allow(clippy::struct_excessive_bools)] // the columns of the table
pub(super) struct FormRow {
    pub(super) id: String,
    pub(super) name: String,
    pub(super) description: String,
    pub(super) kind: String,
    pub(super) status: String,
    pub(super) purpose: String,
    pub(super) anonymous: bool,
    pub(super) allow_change: bool,
    pub(super) consent_text: String,
    pub(super) retention_days: i32,
    pub(super) closes_on: Option<String>,
    #[sqlx(json)]
    pub(super) questions: Vec<Question>,
    pub(super) all_classes: bool,
    pub(super) version: i32,
    pub(super) consent_version: i32,
    pub(super) unpublished_changes: bool,
    pub(super) published_at: Option<String>,
    pub(super) closed_at: Option<String>,
    pub(super) created_by_id: Option<String>,
    pub(super) created_by_name: String,
    pub(super) updated_at: String,
}

/// A group or a person, by name.
#[derive(Debug, Clone, Serialize, ToSchema, FromRow)]
pub struct NameRef {
    /// Its id.
    pub id: String,
    /// Its name.
    pub name: String,
}

/// A form as the lists show it.
#[derive(Debug, Clone, Serialize, ToSchema)]
#[allow(clippy::struct_excessive_bools)] // the legacy's wire shape
#[serde(rename_all = "camelCase")]
pub struct Form {
    /// The form.
    pub id: String,
    /// What it is called.
    pub name: String,
    /// What it is about.
    pub description: String,
    /// `form`, `survey`, `poll` or `consent`.
    pub kind: String,
    /// `draft`, `open` or `closed`; open until the day it stops taking answers is over.
    pub status: String,
    /// What the answers are collected for.
    pub purpose: String,
    /// Whether answers keep no link back to who gave them.
    pub anonymous: bool,
    /// Whether a respondent may change their answers while it is open.
    pub allow_change: bool,
    /// What a respondent agrees to.
    pub consent_text: String,
    /// Days answers are kept.
    pub retention_days: i32,
    /// The last day it takes answers.
    pub closes_on: Option<String>,
    /// The number of the version recipients answer; 0 until it is first published.
    pub version: i32,
    /// Whether the questions or terms were changed after the last publish.
    pub unpublished_changes: bool,
    /// When it first went out.
    pub published_at: Option<String>,
    /// When it was last closed.
    pub closed_at: Option<String>,
    /// How many questions it asks.
    pub question_count: usize,
    /// Whether it is for everyone.
    pub all_classes: bool,
    /// The groups it is for.
    pub classes: Vec<NameRef>,
    /// Who wrote it.
    pub created_by_name: String,
    /// How many it was sent to.
    pub recipients: i64,
    /// How many answered.
    pub answered: i64,
    /// Whether the viewer may read its responses and change it.
    pub can_manage: bool,
    /// When it last changed.
    pub updated_at: String,
}

/// A form with its questions.
#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct FormDetail {
    /// The form.
    #[serde(flatten)]
    pub form: Form,
    /// What it asks.
    #[schema(value_type = Vec<Object>)]
    pub questions: Vec<Question>,
    /// Questions in the version that went out; what they ask for cannot change.
    pub locked_question_ids: Vec<String>,
    /// Who reads the answers besides its author; empty for someone who cannot manage it.
    pub reviewers: Vec<NameRef>,
}

/// `{ "form": … }`.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct FormEnvelope {
    /// The form with its questions.
    pub form: FormDetail,
}

/// Open until the day it stops taking answers is over.
pub(super) fn effective_status(status: &str, closes_on: Option<&str>, today: &str) -> &'static str {
    match status {
        "open" if closes_on.is_some_and(|day| day < today) => "closed",
        "open" => "open",
        "closed" => "closed",
        _ => "draft",
    }
}

/// Whether someone may read a form's responses and change it: the person who wrote it, anyone it
/// names as a reviewer, and whoever holds the right to delete forms, which is the owner and the
/// administrators. Holding `forms.view` or `forms.edit` alone lets a person list forms and write
/// their own, but never read answers they were not given.
pub(super) fn may_manage(access: &Access, created_by: Option<&str>, reviewers: &[String]) -> bool {
    authz::roles::can(&access.role, "forms.delete")
        || created_by == Some(access.member_id.as_str())
        || reviewers.contains(&access.member_id)
}

/// "That form was not found."
pub(super) fn missing() -> AppError {
    ApiError::not_found("That form was not found.").into()
}

/// A form of this institution, or a 404; held for this transaction when `lock` is set.
pub(super) async fn find_form(
    conn: &mut PgConnection,
    workspace: &str,
    id: &str,
    lock: bool,
) -> Result<FormRow, AppError> {
    if lock {
        sqlx::query("select 1 from form where id = $1 and workspace_id = $2 for update")
            .bind(id)
            .bind(workspace)
            .fetch_optional(&mut *conn)
            .await?
            .ok_or_else(missing)?;
    }
    let columns = columns();
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select {columns} from form where form.id = $1 and form.workspace_id = $2"
    )))
    .bind(id)
    .bind(workspace)
    .fetch_optional(conn)
    .await?
    .ok_or_else(missing)
}

fn group_by_form(rows: Vec<(String, String, String)>) -> HashMap<String, Vec<NameRef>> {
    let mut found: HashMap<String, Vec<NameRef>> = HashMap::new();
    for (form, id, name) in rows {
        found.entry(form).or_default().push(NameRef { id, name });
    }
    found
}

/// The groups each form is for, A to Z.
pub(super) async fn classes_of(
    conn: &mut PgConnection,
    form_ids: &[String],
) -> Result<HashMap<String, Vec<NameRef>>, sqlx::Error> {
    let rows: Vec<(String, String, String)> = sqlx::query_as(
        "select fc.form_id, c.id, c.name from form_class fc join school_class c on c.id = fc.class_id
          where fc.form_id = any($1) order by lower(c.name), c.id",
    )
    .bind(form_ids)
    .fetch_all(conn)
    .await?;
    Ok(group_by_form(rows))
}

/// The reviewers of each form, A to Z.
pub(super) async fn reviewers_of(
    conn: &mut PgConnection,
    form_ids: &[String],
) -> Result<HashMap<String, Vec<NameRef>>, sqlx::Error> {
    let rows: Vec<(String, String, String)> = sqlx::query_as(
        r#"select fr.form_id, m.id, u.name from form_reviewer fr
             join workspace_member m on m.id = fr.member_id join "user" u on u.id = m.user_id
            where fr.form_id = any($1) order by lower(u.name), m.id"#,
    )
    .bind(form_ids)
    .fetch_all(conn)
    .await?;
    Ok(group_by_form(rows))
}

/// A stored form as the rules see it.
pub(super) fn input_of(
    row: &FormRow,
    class_ids: Vec<String>,
    reviewer_ids: Vec<String>,
) -> FormInput {
    FormInput {
        name: row.name.clone(),
        description: row.description.clone(),
        kind: FormKind::parse(&row.kind).unwrap_or(FormKind::Form),
        purpose: row.purpose.clone(),
        anonymous: row.anonymous,
        allow_change: row.allow_change,
        consent_text: row.consent_text.clone(),
        retention_days: i64::from(row.retention_days),
        closes_on: row.closes_on.clone(),
        all_classes: row.all_classes,
        class_ids,
        reviewer_ids,
        questions: row.questions.clone(),
    }
}

/// The ids of a list of references.
pub(super) fn ids(list: Option<&Vec<NameRef>>) -> Vec<String> {
    list.map_or_default(|items| items.iter().map(|one| one.id.clone()).collect())
}

/// How many people a form went to and how many answered.
pub(super) async fn use_of(
    conn: &mut PgConnection,
    form_ids: &[String],
) -> Result<HashMap<String, (i64, i64)>, sqlx::Error> {
    let rows: Vec<(String, i64, i64)> = sqlx::query_as(
        "select form_id, count(*), count(responded_at) from form_recipient
          where form_id = any($1) group by form_id",
    )
    .bind(form_ids)
    .fetch_all(conn)
    .await?;
    Ok(rows.into_iter().map(|(id, a, b)| (id, (a, b))).collect())
}

/// Forms as the lists show them.
pub(super) async fn present(
    conn: &mut PgConnection,
    access: &Access,
    rows: Vec<FormRow>,
    today: &str,
) -> Result<Vec<Form>, sqlx::Error> {
    let form_ids: Vec<String> = rows.iter().map(|row| row.id.clone()).collect();
    if form_ids.is_empty() {
        return Ok(Vec::new());
    }
    let classes = classes_of(conn, &form_ids).await?;
    let reviewers = reviewers_of(conn, &form_ids).await?;
    let used = use_of(conn, &form_ids).await?;
    Ok(rows
        .into_iter()
        .map(|row| {
            let (recipients, answered) = used.get(&row.id).copied().unwrap_or((0, 0));
            Form {
                status: effective_status(&row.status, row.closes_on.as_deref(), today).to_owned(),
                classes: classes.get(&row.id).cloned().unwrap_or_default(),
                can_manage: may_manage(
                    access,
                    row.created_by_id.as_deref(),
                    &ids(reviewers.get(&row.id)),
                ),
                question_count: row.questions.len(),
                id: row.id,
                name: row.name,
                description: row.description,
                kind: row.kind,
                purpose: row.purpose,
                anonymous: row.anonymous,
                allow_change: row.allow_change,
                consent_text: row.consent_text,
                retention_days: row.retention_days,
                closes_on: row.closes_on,
                version: row.version,
                unpublished_changes: row.unpublished_changes,
                published_at: row.published_at,
                closed_at: row.closed_at,
                all_classes: row.all_classes,
                created_by_name: row.created_by_name,
                recipients,
                answered,
                updated_at: row.updated_at,
            }
        })
        .collect())
}

/// One form with its questions, as `access` may see it: a draft is seen only by those who manage
/// it, and the reviewers only by them.
pub(super) async fn detail(
    conn: &mut PgConnection,
    access: &Access,
    id: &str,
    today: &str,
) -> Result<FormDetail, AppError> {
    let row = find_form(conn, &access.workspace_id, id, false).await?;
    let questions = row.questions.clone();
    let status = row.status.clone();
    let version = row.version;
    let mut shown = present(conn, access, vec![row], today).await?;
    let reviewers = reviewers_of(conn, &[id.to_owned()])
        .await?
        .remove(id)
        .unwrap_or_default();
    let Some(form) = shown.pop() else {
        return Err(missing());
    };
    if status == "draft" && !form.can_manage {
        return Err(missing());
    }
    let published: Option<sqlx::types::Json<Vec<Question>>> = if version > 0 {
        sqlx::query_scalar("select questions from form_version where form_id = $1 and number = $2")
            .bind(id)
            .bind(version)
            .fetch_optional(&mut *conn)
            .await?
    } else {
        None
    };
    let manage = form.can_manage;
    Ok(FormDetail {
        locked_question_ids: published
            .map_or_default(|list| list.0.into_iter().map(|q| q.id).collect()),
        reviewers: if manage { reviewers } else { Vec::new() },
        form,
        questions,
    })
}
