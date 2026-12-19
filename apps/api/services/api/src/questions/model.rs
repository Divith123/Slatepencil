//! What the question bank returns, and the reads and checks every route of it shares.

use api_contract::ApiError;
use authz::roles::can;
use serde::Serialize;
use sqlx::{FromRow, PgConnection, types::Json};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::{error::AppError, extract::access::Access};

/// `YYYY-MM-DD"T"HH24:MI:SS.MS"Z"`, how the legacy printed a timestamp (`toISOString`).
pub(crate) const ISO: &str = r#"'YYYY-MM-DD"T"HH24:MI:SS.MS"Z"'"#;

/// One choice of a question. The key (`correct`) is only ever sent to those who may write papers.
#[derive(Debug, Clone, Serialize, ToSchema, serde::Deserialize, PartialEq, Eq)]
pub struct QuestionChoice {
    /// The choice.
    pub id: String,
    /// What it says.
    pub text: String,
    /// Whether it is the right one; left out for those who may not know.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub correct: Option<bool>,
}

impl QuestionChoice {
    /// The choice as sent out: with its key only if `with_key`.
    pub(crate) fn shown(&self, with_key: bool) -> Self {
        Self {
            id: self.id.clone(),
            text: self.text.clone(),
            correct: if with_key { self.correct } else { None },
        }
    }
}

/// Whether the person may see which choice is right: those who write questions and papers.
pub(crate) fn may_know_key(access: &Access) -> bool {
    can(&access.role, "questions.edit")
}

/// Whether the person wrote the thing, or oversees the question bank and so may change what others wrote.
pub(crate) fn may_change(access: &Access, writer: Option<&str>) -> bool {
    writer == Some(access.member_id.as_str()) || can(&access.role, "questions.delete")
}

/// A question as stored.
#[derive(Debug, Clone, FromRow)]
pub(super) struct QuestionRow {
    pub(super) id: String,
    pub(super) subject_id: String,
    pub(super) subject_name: String,
    pub(super) status: String,
    pub(super) approved_version: Option<i32>,
    pub(super) updated_at: String,
}

/// One version of a question as stored.
#[derive(Debug, Clone, FromRow)]
pub(crate) struct VersionRow {
    pub(crate) id: String,
    pub(crate) version: i32,
    pub(crate) status: String,
    pub(crate) stem: String,
    pub(crate) explanation: String,
    pub(crate) difficulty: String,
    pub(crate) tags: Vec<String>,
    pub(crate) marks: i32,
    pub(crate) options: Json<Vec<QuestionChoice>>,
    pub(crate) created_by_id: Option<String>,
    pub(crate) created_by_name: String,
    pub(crate) submitted_by_id: Option<String>,
    pub(crate) submitted_by_name: String,
    pub(crate) submitted_at: Option<String>,
    pub(crate) reviewed_by_name: String,
    pub(crate) reviewed_at: Option<String>,
    pub(crate) review_note: String,
    pub(crate) self_approved: bool,
}

/// The columns of a version, moments as ISO strings.
pub(super) fn version_columns(alias: &str) -> String {
    let a = alias;
    format!(
        "{a}.id, {a}.version, {a}.status, {a}.stem, {a}.explanation, {a}.difficulty,
         {a}.tags, {a}.marks, {a}.options, {a}.created_by_id, {a}.created_by_name, {a}.submitted_by_id,
         {a}.submitted_by_name, to_char({a}.submitted_at, {ISO}) as submitted_at, {a}.reviewed_by_name,
         to_char({a}.reviewed_at, {ISO}) as reviewed_at, {a}.review_note, {a}.self_approved"
    )
}

/// A version of a question as the screens show it.
#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct QuestionVersion {
    /// The version.
    pub id: String,
    /// Its number, from 1.
    pub version: i32,
    /// `draft`, `in-review`, `approved` or `superseded`.
    pub status: String,
    /// The question.
    pub stem: String,
    /// The explanation of the answer.
    pub explanation: String,
    /// `easy`, `medium` or `hard`.
    pub difficulty: String,
    /// The tags.
    pub tags: Vec<String>,
    /// The marks it carries.
    pub marks: i32,
    /// The choices.
    pub options: Vec<QuestionChoice>,
    /// Who wrote it.
    pub created_by_name: String,
    /// Who sent it for review.
    pub submitted_by_name: String,
    /// When it was sent.
    pub submitted_at: Option<String>,
    /// Who decided on it.
    pub reviewed_by_name: String,
    /// When.
    pub reviewed_at: Option<String>,
    /// What the reviewer asked to change, when the version was sent back.
    pub review_note: String,
    /// The approver wrote it, which only the founder may do.
    pub self_approved: bool,
    /// The viewer wrote this version or sent it for review, so someone else has to approve it.
    pub own_work: bool,
    /// The viewer may rewrite, send or discard it: its writer, or those who oversee the bank.
    pub may_change: bool,
}

impl VersionRow {
    pub(super) fn dto(&self, access: &Access) -> QuestionVersion {
        let with_key = may_know_key(access);
        let mine = |id: &Option<String>| id.as_deref() == Some(access.member_id.as_str());
        QuestionVersion {
            id: self.id.clone(),
            version: self.version,
            status: self.status.clone(),
            stem: self.stem.clone(),
            explanation: self.explanation.clone(),
            difficulty: self.difficulty.clone(),
            tags: self.tags.clone(),
            marks: self.marks,
            options: self.options.0.iter().map(|o| o.shown(with_key)).collect(),
            created_by_name: self.created_by_name.clone(),
            submitted_by_name: self.submitted_by_name.clone(),
            submitted_at: self.submitted_at.clone(),
            reviewed_by_name: self.reviewed_by_name.clone(),
            reviewed_at: self.reviewed_at.clone(),
            review_note: self.review_note.clone(),
            self_approved: self.self_approved,
            own_work: mine(&self.created_by_id) || mine(&self.submitted_by_id),
            may_change: may_change(access, self.created_by_id.as_deref()),
        }
    }
}

const NOT_FOUND: &str = "That question was not found.";

/// A question of this institution with its subject's name, or a 404.
pub(super) async fn find(
    conn: &mut PgConnection,
    workspace_id: &str,
    id: &str,
) -> Result<QuestionRow, AppError> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select q.id, q.subject_id, s.name as subject_name, q.status, q.approved_version,
                to_char(q.updated_at, {ISO}) as updated_at
           from question q join subject s on s.id = q.subject_id
          where q.id = $1 and q.workspace_id = $2"
    )))
    .bind(id)
    .bind(workspace_id)
    .fetch_optional(conn)
    .await?
    .ok_or_else(|| ApiError::not_found(NOT_FOUND).into())
}

/// Locks the question and reads its versions, oldest first; a question that is not this
/// institution's is a 404.
pub(super) async fn lock(
    conn: &mut PgConnection,
    workspace_id: &str,
    id: &str,
) -> Result<Vec<VersionRow>, AppError> {
    sqlx::query("select 1 from question where id = $1 and workspace_id = $2 for update")
        .bind(id)
        .bind(workspace_id)
        .fetch_optional(&mut *conn)
        .await?
        .ok_or_else(|| ApiError::not_found(NOT_FOUND))?;
    Ok(sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select {} from question_version v where v.question_id = $1 order by v.version",
        version_columns("v")
    )))
    .bind(id)
    .fetch_all(conn)
    .await?)
}

/// Refuses a subject that is not this institution's.
pub(crate) async fn assert_subject(
    conn: &mut PgConnection,
    workspace_id: &str,
    subject_id: &str,
) -> Result<(), AppError> {
    let found: bool = sqlx::query_scalar(
        "select exists (select 1 from subject where id = $1 and workspace_id = $2)",
    )
    .bind(subject_id)
    .bind(workspace_id)
    .fetch_one(conn)
    .await?;
    if found {
        Ok(())
    } else {
        Err(ApiError::not_found("That {subject} was not found.").into())
    }
}

/// Writes one line of a question's history, in the caller's transaction, so a change and its record
/// stand or fall together. History is only ever added to.
pub(crate) async fn record_event(
    conn: &mut PgConnection,
    access: &Access,
    question_id: &str,
    version: i32,
    kind: &str,
    note: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "insert into question_event (id, workspace_id, question_id, version, kind, note, actor_id, actor_name)
         values ($1, $2, $3, $4, $5, $6, $7, $8)",
    )
    .bind(Uuid::new_v4().to_string())
    .bind(&access.workspace_id)
    .bind(question_id)
    .bind(version)
    .bind(kind)
    .bind(note)
    .bind(&access.member_id)
    .bind(&access.user.name)
    .execute(conn)
    .await?;
    Ok(())
}

/// Whether another person holds the right to approve, so the founder cannot approve their own work.
pub(super) async fn another_approver(
    conn: &mut PgConnection,
    access: &Access,
) -> Result<bool, sqlx::Error> {
    let roles: Vec<String> = sqlx::query_scalar(
        "select role from workspace_member where workspace_id = $1 and id <> $2",
    )
    .bind(&access.workspace_id)
    .bind(&access.member_id)
    .fetch_all(conn)
    .await?;
    Ok(roles.iter().any(|role| can(role, "questions.delete")))
}

/// Whether a version or blueprint written by `writers` may be approved by this person.
///
/// # Errors
///
/// A 403 when another person must approve it.
pub(super) async fn check_approver(
    conn: &mut PgConnection,
    access: &Access,
    writers: &[Option<&str>],
) -> Result<bool, AppError> {
    use domain_academic::questions::{Approval, approval};
    let others = if writers.contains(&Some(access.member_id.as_str()))
        && access.role == authz::roles::OWNER_ROLE
    {
        another_approver(conn, access).await?
    } else {
        false
    };
    match approval(
        writers,
        &access.member_id,
        access.role == authz::roles::OWNER_ROLE,
        others,
    ) {
        Approval::Independent => Ok(false),
        Approval::SelfApproved => Ok(true),
        Approval::Refused => Err(ApiError::Forbidden(
            "Another person must approve this; the one who wrote it cannot.".to_owned(),
        )
        .into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::extract::access::SessionUser;

    fn access(role: &str) -> Access {
        Access {
            user: SessionUser {
                id: "u".to_owned(),
                name: "Someone".to_owned(),
            },
            workspace_id: "w".to_owned(),
            member_id: "m".to_owned(),
            role: role.to_owned(),
        }
    }

    fn choice() -> QuestionChoice {
        QuestionChoice {
            id: "c".to_owned(),
            text: "A".to_owned(),
            correct: Some(true),
        }
    }

    #[test]
    fn only_those_who_write_questions_know_which_choice_is_right() {
        for (role, knows) in [
            ("owner", true),
            ("admin", true),
            ("teacher", true),
            ("staff", false),
            ("accountant", false),
            ("no-such-role", false),
        ] {
            let who = access(role);
            assert_eq!(may_know_key(&who), knows, "{role}");
            assert_eq!(
                choice().shown(may_know_key(&who)).correct,
                knows.then_some(true),
                "{role}"
            );
        }
        let sent = serde_json::to_value(choice().shown(false)).unwrap();
        assert!(sent.get("correct").is_none(), "{sent}");
    }

    #[test]
    fn a_version_hides_its_key_from_a_viewer_who_does_not_write_questions() {
        let row = VersionRow {
            id: "v".to_owned(),
            version: 1,
            status: "approved".to_owned(),
            stem: "Which?".to_owned(),
            explanation: String::new(),
            difficulty: "easy".to_owned(),
            tags: vec![],
            marks: 1,
            options: Json(vec![choice()]),
            created_by_id: Some("m".to_owned()),
            created_by_name: "Someone".to_owned(),
            submitted_by_id: None,
            submitted_by_name: String::new(),
            submitted_at: None,
            reviewed_by_name: String::new(),
            reviewed_at: None,
            review_note: String::new(),
            self_approved: false,
        };
        assert_eq!(row.dto(&access("teacher")).options[0].correct, Some(true));
        assert_eq!(row.dto(&access("staff")).options[0].correct, None);
        assert!(
            row.dto(&access("staff")).own_work,
            "their own work is theirs whatever they may see"
        );
    }

    #[test]
    fn a_writer_or_an_overseer_may_change_what_was_written() {
        assert!(may_change(&access("teacher"), Some("m")));
        assert!(!may_change(&access("teacher"), Some("other")));
        assert!(!may_change(&access("teacher"), None));
        assert!(may_change(&access("admin"), Some("other")));
        assert!(may_change(&access("owner"), None));
        assert!(!may_change(&access("staff"), Some("other")));
    }
}
