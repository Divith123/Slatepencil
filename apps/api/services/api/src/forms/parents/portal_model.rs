//! A form as a parent sees it: the forms sent for their children, each with the answers given.

use api_contract::ApiError;
use domain_operations::forms::{FormKind, Question, ResponseFact, asks_consent, recipient_state};
use serde::Serialize;
use serde_json::{Map, Value};
use sqlx::{FromRow, PgConnection};
use utoipa::ToSchema;

use crate::forms::{
    model::{ISO, effective_status},
    sending::recipients::person_name,
};
use crate::{error::AppError, extract::kinds::Parent, shared::workspace_now};

const GONE: &str = "That form was not found.";

/// One form waiting on, or answered for, one of a parent's children.
#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct PortalFormItem {
    /// The form.
    pub form_id: String,
    /// The child.
    pub person_id: String,
    /// The child's name.
    pub person_name: String,
    /// What the version they answer is called.
    pub name: String,
    /// What it is about.
    pub description: String,
    /// `form`, `survey`, `poll` or `consent`.
    pub kind: String,
    /// `waiting`, `answered`, `given`, `declined`, `withdrawn`, `renew`, `erased` or `closed`.
    pub state: String,
    /// The last day it takes answers.
    pub closes_on: Option<String>,
    /// When it was answered.
    pub answered_at: Option<String>,
}

/// One form for one child, with any answers already given.
#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct PortalForm {
    /// The form as the list shows it.
    #[serde(flatten)]
    pub item: PortalFormItem,
    /// What the answers are collected for.
    pub purpose: String,
    /// What a respondent agrees to.
    pub consent_text: String,
    /// Days answers are kept.
    pub retention_days: i32,
    /// Whether answers keep no link back.
    pub anonymous: bool,
    /// What it asks.
    #[schema(value_type = Vec<Object>)]
    pub questions: Vec<Question>,
    /// What was given before; empty on an anonymous form, which keeps no link back.
    #[schema(value_type = Object)]
    pub answers: Value,
    /// `given`, `declined` or `withdrawn`.
    pub consent: Option<String>,
    /// Whether answers may be sent or changed now.
    pub can_answer: bool,
    /// Whether consent that was given may be taken back.
    pub can_withdraw: bool,
}

/// `{ "forms": [ … ] }`.
#[derive(Debug, Serialize, ToSchema)]
pub struct PortalFormList {
    /// What waits first, then what was answered.
    pub forms: Vec<PortalFormItem>,
}

/// `{ "form": … }`.
#[derive(Debug, Serialize, ToSchema)]
pub struct PortalFormEnvelope {
    /// The form.
    pub form: PortalForm,
}

#[derive(FromRow)]
pub(in crate::forms) struct Found {
    pub(in crate::forms) recipient_id: String,
    pub(in crate::forms) responded_at: Option<String>,
    pub(in crate::forms) form_id: String,
    pub(in crate::forms) kind: String,
    pub(in crate::forms) status: String,
    pub(in crate::forms) anonymous: bool,
    pub(in crate::forms) allow_change: bool,
    pub(in crate::forms) closes_on: Option<String>,
    pub(in crate::forms) consent_version: i32,
    pub(in crate::forms) version_number: i32,
    pub(in crate::forms) name: String,
    pub(in crate::forms) description: String,
    pub(in crate::forms) purpose: String,
    pub(in crate::forms) consent_text: String,
    pub(in crate::forms) retention_days: i32,
    #[sqlx(json)]
    pub(in crate::forms) questions: Vec<Question>,
    pub(in crate::forms) person_id: String,
    pub(in crate::forms) first_name: String,
    pub(in crate::forms) last_name: String,
    pub(in crate::forms) response_id: Option<String>,
    pub(in crate::forms) response_version: Option<i32>,
    #[sqlx(json(nullable))]
    pub(in crate::forms) response_answers: Option<Value>,
    pub(in crate::forms) response_consent: Option<String>,
}

const SELECT: &str = "select r.id as recipient_id, to_char(r.responded_at, {ISO}) as responded_at,
        f.id as form_id, f.kind, f.status, f.anonymous, f.allow_change, f.closes_on::text as closes_on,
        f.consent_version, v.number as version_number, v.name, v.description, v.purpose,
        v.consent_text, v.retention_days, v.questions,
        s.id as person_id, s.first_name, s.last_name,
        fr.id as response_id, fr.version as response_version, fr.answers as response_answers,
        fr.consent as response_consent
   from form_recipient r
   join form f on f.id = r.form_id
   join form_version v on v.form_id = f.id and v.number = f.version
   join student s on s.id = r.student_id
   left join form_response fr on fr.recipient_id = r.id
  where f.workspace_id = $1 and r.student_id = any($2)";

pub(in crate::forms) fn select() -> String {
    SELECT.replace("{ISO}", ISO)
}

pub(in crate::forms) fn children_of(parent: &Parent) -> Vec<String> {
    parent.children.iter().map(|c| c.id.clone()).collect()
}

pub(in crate::forms) fn summary(found: &Found, today: &str) -> PortalFormItem {
    let asks = asks_consent(
        FormKind::parse(&found.kind).unwrap_or(FormKind::Form),
        &found.consent_text,
    );
    let state = recipient_state(
        asks,
        found.anonymous,
        found.consent_version,
        found.responded_at.is_some(),
        found.response_version.map(|version| ResponseFact {
            version,
            consent: found.response_consent.as_deref(),
        }),
    );
    let closed = effective_status(&found.status, found.closes_on.as_deref(), today) != "open";
    PortalFormItem {
        form_id: found.form_id.clone(),
        person_id: found.person_id.clone(),
        person_name: person_name(&found.first_name, &found.last_name),
        name: found.name.clone(),
        description: found.description.clone(),
        kind: found.kind.clone(),
        state: if closed && state.as_str() == "waiting" {
            "closed".to_owned()
        } else {
            state.as_str().to_owned()
        },
        closes_on: found.closes_on.clone(),
        answered_at: found.responded_at.clone(),
    }
}

pub(in crate::forms) fn item(found: Found, today: &str) -> PortalForm {
    let asks = asks_consent(
        FormKind::parse(&found.kind).unwrap_or(FormKind::Form),
        &found.consent_text,
    );
    let responded = found.responded_at.is_some();
    let has_response = found.response_id.is_some();
    let open = effective_status(&found.status, found.closes_on.as_deref(), today) == "open";
    PortalForm {
        item: summary(&found, today),
        can_answer: open
            && (!responded || (!found.anonymous && (!has_response || asks || found.allow_change))),
        can_withdraw: !found.anonymous
            && asks
            && found.response_consent.as_deref() == Some("given"),
        answers: if found.anonymous {
            Value::Object(Map::new())
        } else {
            found
                .response_answers
                .unwrap_or_else(|| Value::Object(Map::new()))
        },
        consent: if found.anonymous {
            None
        } else {
            found.response_consent
        },
        purpose: found.purpose,
        consent_text: found.consent_text,
        retention_days: found.retention_days,
        anonymous: found.anonymous,
        questions: found.questions,
    }
}

/// The form sent for one of the parent's children, held for this transaction when `lock` is set.
pub(in crate::forms) async fn present(
    conn: &mut PgConnection,
    parent: &Parent,
    form: &str,
    person: &str,
    lock: bool,
) -> Result<Found, AppError> {
    let sql = format!(
        "{} and r.form_id = $3 and r.student_id = $4{}",
        select(),
        if lock { " for update of r" } else { "" }
    );
    sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(&parent.workspace_id)
        .bind(children_of(parent))
        .bind(form)
        .bind(person)
        .fetch_optional(conn)
        .await?
        .ok_or_else(|| ApiError::not_found(GONE).into())
}

pub(in crate::forms) async fn read(
    conn: &mut PgConnection,
    parent: &Parent,
    form: &str,
    person: &str,
) -> Result<PortalForm, AppError> {
    let found = present(conn, parent, form, person, false).await?;
    let today = workspace_now::today(conn, &parent.workspace_id).await?;
    Ok(item(found, &today))
}
