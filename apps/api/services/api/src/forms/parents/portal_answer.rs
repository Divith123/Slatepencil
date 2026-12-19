//! Judging and storing what a parent answers.

use api_contract::ApiError;
use domain_operations::forms::{FormKind, answer_problems, asks_consent, clean_answers};
use serde_json::{Map, Value};
use sqlx::{PgConnection, types::Json as SqlJson};
use uuid::Uuid;

use crate::forms::{parents::portal_model::Found, request::input};
use crate::{error::AppError, extract::kinds::Parent};

/// The consent decision a respondent gave, and the answers to keep, once both are found fit.
pub(in crate::forms) fn judge_answers(
    found: &Found,
    patch: &input::AnswerPatch,
) -> Result<(Option<&'static str>, Map<String, Value>), AppError> {
    let kind = FormKind::parse(&found.kind).unwrap_or(FormKind::Form);
    let mut consent = None;
    if asks_consent(kind, &found.consent_text) {
        let Some(agreed) = patch.consent else {
            return Err(ApiError::invalid("Say whether you agree.").into());
        };
        if !agreed && kind != FormKind::Consent {
            return Err(ApiError::invalid(
                "This form can only be sent if you agree to what it says. Leave it unanswered if you do not.",
            )
            .into());
        }
        consent = Some(if agreed { "given" } else { "declined" });
    }
    if consent == Some("declined") {
        return Ok((consent, Map::new()));
    }
    if let Some(problem) = answer_problems(&found.questions, &patch.answers)
        .into_iter()
        .next()
    {
        let at = problem
            .id
            .as_ref()
            .and_then(|id| found.questions.iter().position(|q| &q.id == id));
        return Err(ApiError::invalid(match at {
            Some(index) => format!("Question {}: {}", index + 1, problem.message),
            None => problem.message,
        })
        .into());
    }
    Ok((consent, clean_answers(&found.questions, &patch.answers)))
}

/// Writes the response: the first for this child, a change to it, or the one anonymous answer
/// that keeps no link back; and records that the recipient answered.
pub(in crate::forms) async fn store_response(
    conn: &mut PgConnection,
    parent: &Parent,
    form_id: &str,
    found: &Found,
    consent: Option<&str>,
    answers: &Map<String, Value>,
) -> Result<(), AppError> {
    let asks = asks_consent(
        FormKind::parse(&found.kind).unwrap_or(FormKind::Form),
        &found.consent_text,
    );
    let responded = found.responded_at.is_some();
    if found.anonymous {
        if responded {
            return Err(
                ApiError::conflict("already-answered", "This has already been answered.").into(),
            );
        }
        sqlx::query(
            "insert into form_response (id, form_id, version, answers, consent, submitted_at,
                expires_at, created_at, updated_at)
             values ($1, $2, $3, $4, $5, now() at time zone 'utc',
                (now() at time zone 'utc') + make_interval(days => $6),
                now() at time zone 'utc', now() at time zone 'utc')",
        )
        .bind(Uuid::new_v4().to_string())
        .bind(form_id)
        .bind(found.version_number)
        .bind(SqlJson(answers))
        .bind(consent)
        .bind(found.retention_days)
        .execute(&mut *conn)
        .await?;
    } else if let Some(response) = &found.response_id {
        if !asks && !found.allow_change {
            return Err(ApiError::conflict(
                "no-changes",
                "Answers were sent, and this form does not take changes.",
            )
            .into());
        }
        sqlx::query(
            "update form_response set version = $2, answers = $3, consent = $4,
                responded_by_user_id = $5, responded_by_name = $6,
                submitted_at = now() at time zone 'utc',
                expires_at = (now() at time zone 'utc') + make_interval(days => $7),
                updated_at = now() at time zone 'utc'
              where id = $1",
        )
        .bind(response)
        .bind(found.version_number)
        .bind(SqlJson(answers))
        .bind(consent)
        .bind(&parent.access.user.id)
        .bind(&parent.access.user.name)
        .bind(found.retention_days)
        .execute(&mut *conn)
        .await?;
    } else {
        sqlx::query(
            "insert into form_response (id, form_id, version, recipient_id, student_id, answers,
                consent, responded_by_user_id, responded_by_name, submitted_at, expires_at,
                created_at, updated_at)
             values ($1, $2, $3, $4, $5, $6, $7, $8, $9, now() at time zone 'utc',
                (now() at time zone 'utc') + make_interval(days => $10),
                now() at time zone 'utc', now() at time zone 'utc')",
        )
        .bind(Uuid::new_v4().to_string())
        .bind(form_id)
        .bind(found.version_number)
        .bind(&found.recipient_id)
        .bind(&found.person_id)
        .bind(SqlJson(answers))
        .bind(consent)
        .bind(&parent.access.user.id)
        .bind(&parent.access.user.name)
        .bind(found.retention_days)
        .execute(&mut *conn)
        .await?;
    }
    Ok(())
}
