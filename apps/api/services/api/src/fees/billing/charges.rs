//! Raising one charge against several students, changing a charge, and removing one nobody has paid.
//!
//! Raising charges is the write a client retries, so it takes an `Idempotency-Key`: the same key with
//! the same content returns the first answer instead of billing everyone twice.

use api_contract::ApiError;
use axum::{
    Json,
    extract::State,
    http::{HeaderMap, HeaderValue, StatusCode},
    response::{IntoResponse, Response},
};
use domain_core::idempotency::{IdempotencyKey, payload_hash};
use persistence::tenant::TenantTx;
use serde::Serialize;
use serde_json::{Value, json};
use sqlx::PgPool;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::fees::{
    FeesEdit,
    request::fields::{
        NOTE_MAX, loose_text, parse_discount, read_amount, read_due_date, read_name,
    },
    request::kit::Kept,
    request::replay::{earlier_attempt, remember},
};
use crate::{
    error::{AppError, is_unique_violation},
    extract::access::{Access, Permitted},
    http::JsonBody,
    scholarships::awarding::application::sync_students,
    state::AppState,
};

const OPERATION: &str = "fees.charges.create";

/// How many charges were raised.
#[derive(Debug, Serialize, ToSchema)]
pub struct Created {
    /// One per student.
    pub created: i64,
}

/// Charges to raise, once every rule that needs no database has passed.
struct Raise {
    students: Vec<String>,
    name: String,
    amount: i64,
    due_date: String,
    discount: i64,
    discount_note: String,
    key: Option<IdempotencyKey>,
}

impl Raise {
    fn parse(kept: &Kept, header_key: Option<&str>) -> Result<Self, ApiError> {
        let mut students: Vec<String> = Vec::new();
        for id in kept
            .get("studentIds")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
        {
            if !students.iter().any(|seen| seen == id) {
                students.push(id.to_owned());
            }
        }
        let name = read_name(kept.get("name"), "charge")?;
        let amount = read_amount(kept.get("amount"))?;
        let due_date = read_due_date(kept.get("dueDate"))?;
        let discount = match kept.get("discount") {
            None => Some(0),
            some => parse_discount(some),
        };
        let discount = discount
            .filter(|discount| *discount <= amount)
            .ok_or_else(|| ApiError::invalid("The discount cannot be more than the amount."))?;
        let discount_note = if discount > 0 {
            loose_text(kept.get("discountNote"), NOTE_MAX)
        } else {
            String::new()
        };
        let key = header_key
            .map(IdempotencyKey::parse)
            .transpose()
            .map_err(|e| ApiError::invalid(e.to_string()))?;
        Ok(Self {
            students,
            name,
            amount,
            due_date,
            discount,
            discount_note,
            key,
        })
    }

    fn fingerprint(&self) -> String {
        let mut students = self.students.clone();
        students.sort();
        payload_hash(&json!({
            "studentIds": students,
            "name": self.name,
            "amount": self.amount,
            "dueDate": self.due_date,
            "discount": self.discount,
            "discountNote": self.discount_note,
        }))
    }
}

enum Stopped {
    Api(ApiError),
    Db(sqlx::Error),
}

impl From<sqlx::Error> for Stopped {
    fn from(error: sqlx::Error) -> Self {
        Self::Db(error)
    }
}

impl From<ApiError> for Stopped {
    fn from(error: ApiError) -> Self {
        Self::Api(error)
    }
}

impl From<AppError> for Stopped {
    fn from(error: AppError) -> Self {
        Self::Api(error.0)
    }
}

async fn write(pool: &PgPool, access: &Access, run: &Raise) -> Result<(), Stopped> {
    let workspace = access.workspace_id.as_str();
    let mut tx = TenantTx::begin(pool, workspace).await?;
    let conn = tx.conn();
    let found: i64 =
        sqlx::query_scalar("select count(*) from student where workspace_id = $1 and id = any($2)")
            .bind(workspace)
            .bind(&run.students)
            .fetch_one(&mut *conn)
            .await?;
    if usize::try_from(found).ok() != Some(run.students.len()) {
        return Err(ApiError::not_found("One of those {person.many} was not found.").into());
    }
    sqlx::query(
        "insert into fee_charge (id, workspace_id, student_id, name, amount, discount, discount_note, due_date,
                                 created_at, updated_at)
         select gen_random_uuid()::text, $1, s.id, $3, $4, $5, $6, $7::date,
                now() at time zone 'utc', now() at time zone 'utc'
           from unnest($2::text[]) with ordinality as s(id, position) order by s.position",
    )
    .bind(workspace)
    .bind(&run.students)
    .bind(&run.name)
    .bind(run.amount)
    .bind(run.discount)
    .bind(&run.discount_note)
    .bind(&run.due_date)
    .execute(&mut *conn)
    .await?;
    sync_students(conn, workspace, &run.students).await?;
    if let Some(key) = &run.key {
        remember(
            conn,
            workspace,
            OPERATION,
            key,
            &run.fingerprint(),
            ("fee_charge_batch", &Uuid::new_v4().to_string()),
        )
        .await?;
    }
    crate::ledger::charges_changed(conn, access, crate::ledger::Scope::Students(&run.students))
        .await?;
    tx.commit().await?;
    Ok(())
}

fn answer(run: &Raise, replay: bool) -> Response {
    let created = Created {
        created: i64::try_from(run.students.len()).unwrap_or(i64::MAX),
    };
    if replay {
        let mut response = (StatusCode::OK, Json(created)).into_response();
        response
            .headers_mut()
            .insert("idempotent-replay", HeaderValue::from_static("true"));
        response
    } else {
        (StatusCode::CREATED, Json(created)).into_response()
    }
}

/// Charge one or more students an amount, for example a fine or an extra fee.
///
/// Send an `Idempotency-Key` header so a retry after a timeout answers with what the first send did
/// instead of billing everyone again. Reusing a key with a different charge is a 409.
#[utoipa::path(
    post,
    path = "/v1/fees/charges",
    tag = "fees",
    request_body(content = Value, description = "studentIds (1 to 500), name, amount (minor units), dueDate, discount?, discountNote?"),
    params(("Idempotency-Key" = Option<String>, Header, description = "8 to 64 of A-Z a-z 0-9 . _ : -")),
    responses(
        (status = 201, description = "Raised", body = Created),
        (status = 200, description = "A retry of an attempt that had already landed", body = Created),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, description = "One of the students is not here", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "The key was used for different charges", body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::fees) async fn create(
    State(state): State<AppState>,
    access: Permitted<FeesEdit>,
    headers: HeaderMap,
    JsonBody(body): JsonBody,
) -> Result<Response, AppError> {
    let kept = crate::fees::request::dto::charges_body(&body)?;
    let key = headers.get("idempotency-key").and_then(|v| v.to_str().ok());
    let run = Raise::parse(&kept, key)?;
    let workspace = access.workspace_id.as_str();
    if let Some(key) = &run.key
        && earlier_attempt(
            &state.pool,
            workspace,
            OPERATION,
            key,
            &run.fingerprint(),
            "charge",
        )
        .await?
        .is_some()
    {
        return Ok(answer(&run, true));
    }
    match write(&state.pool, &access, &run).await {
        Ok(()) => Ok(answer(&run, false)),
        Err(Stopped::Api(error)) => Err(error.into()),
        Err(Stopped::Db(error)) => {
            if is_unique_violation(&error)
                && let Some(key) = &run.key
                && earlier_attempt(
                    &state.pool,
                    workspace,
                    OPERATION,
                    key,
                    &run.fingerprint(),
                    "charge",
                )
                .await?
                .is_some()
            {
                return Ok(answer(&run, true));
            }
            Err(error.into())
        }
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::fees::request::dto::charges_body;

    fn raise(body: &Value) -> Result<Raise, ApiError> {
        Raise::parse(&charges_body(body)?, None)
    }

    const STUDENT: &str = "3f2c1a9e-0000-4000-8000-000000000001";

    #[test]
    fn students_are_counted_once_and_the_discount_may_not_pass_the_amount() {
        let run = raise(&json!({"studentIds": [STUDENT, STUDENT], "name": " Bus  fee ", "amount": 500, "dueDate": "2026-05-01"}))
            .unwrap();
        assert_eq!(
            (run.students.len(), run.name.as_str(), run.discount),
            (1, "Bus fee", 0)
        );
        let said = |body: Value| raise(&body).err().map(|e| e.to_string());
        assert_eq!(
            said(
                json!({"studentIds": [STUDENT], "name": "x", "amount": 500, "dueDate": "2026-05-01", "discount": 600})
            ),
            Some("The discount cannot be more than the amount.".to_owned())
        );
        assert_eq!(
            said(
                json!({"studentIds": [STUDENT], "name": "x", "amount": 500, "dueDate": "2026-05-01", "discount": null})
            ),
            Some("The discount cannot be more than the amount.".to_owned())
        );
        assert_eq!(
            said(
                json!({"studentIds": [STUDENT], "name": "x", "amount": 500, "dueDate": "1999-05-01"})
            ),
            Some("Choose the date it falls due.".to_owned())
        );
    }

    #[test]
    fn a_concession_note_is_kept_only_with_a_concession() {
        let with = raise(&json!({"studentIds": [STUDENT], "name": "x", "amount": 500, "dueDate": "2026-05-01", "discount": 50, "discountNote": " staff  child "})).unwrap();
        assert_eq!(with.discount_note, "staff child");
        let without = raise(&json!({"studentIds": [STUDENT], "name": "x", "amount": 500, "dueDate": "2026-05-01", "discountNote": "kept?"})).unwrap();
        assert_eq!(without.discount_note, "");
    }

    #[test]
    fn the_same_charge_has_one_fingerprint_whatever_the_order_of_students() {
        let other = "3f2c1a9e-0000-4000-8000-000000000002";
        let a = raise(&json!({"studentIds": [STUDENT, other], "name": "x", "amount": 5, "dueDate": "2026-05-01"})).unwrap();
        let b = raise(&json!({"studentIds": [other, STUDENT], "name": "x", "amount": 5, "dueDate": "2026-05-01"})).unwrap();
        assert_eq!(a.fingerprint(), b.fingerprint());
    }
}
