//! Changing a student, and the timeline entry that says what changed.

use axum::{
    Json,
    extract::{Path, State},
};
use domain_core::{names::full_name, text::escape_braces};
use persistence::{
    outbox::{self, NewEvent},
    tenant::TenantTx,
};
use serde_json::{Value, json};
use sqlx::PgConnection;

use super::{
    input::{self, StudentInput},
    list::StudentEnvelope,
    model::{self, Student},
    write::{conflict, placement, this_year},
};
use crate::{
    error::AppError,
    extract::access::Permitted,
    http::{JsonBody, record_id},
    shared::activity::{self, Entry},
    shared::policies::StudentsEdit,
    state::AppState,
};

/// The fields of a student that the timeline reports changes to, in the order they are told.
const FIELDS: [(&str, &str); 8] = [
    ("name", "name"),
    ("admissionNumber", "{idNumber}"),
    ("className", "{group}"),
    ("sectionName", "{section}"),
    ("gender", "gender"),
    ("dateOfBirth", "date of birth"),
    ("admissionDate", "{joinDate}"),
    ("address", "address"),
];

fn read(student: &Student, field: &str) -> String {
    let s = &student.summary;
    let shown = |v: &Option<String>| v.as_deref().unwrap_or("").trim().to_owned();
    match field {
        "name" => full_name(&s.first_name, Some(&s.last_name)),
        "admissionNumber" => shown(&s.admission_number),
        "className" => shown(&s.class_name),
        "sectionName" => shown(&s.section_name),
        "gender" => shown(&s.gender),
        "dateOfBirth" => shown(&s.date_of_birth),
        "admissionDate" => shown(&student.admission_date),
        "address" => student.address.trim().to_owned(),
        _ => String::new(),
    }
}

/// What differs between a student before and after an edit, and how the timeline words it.
fn describe(before: &Student, after: &Student) -> Option<(String, Value)> {
    let changes: Vec<(String, String, String, String)> = FIELDS
        .iter()
        .filter_map(|(field, label)| {
            let (from, to) = (read(before, field), read(after, field));
            (from != to).then(|| ((*field).to_owned(), (*label).to_owned(), from, to))
        })
        .collect();
    let said = match changes.as_slice() {
        [] => return None,
        [(_, label, from, to)] if from.is_empty() => {
            format!("set the {label} to {}", escape_braces(to))
        }
        [(_, label, from, to)] if to.is_empty() => {
            format!("cleared the {label} (was {})", escape_braces(from))
        }
        [(_, label, from, to)] => format!(
            "changed the {label} from {} to {}",
            escape_braces(from),
            escape_braces(to)
        ),
        many => {
            let mut labels: Vec<&str> = many.iter().map(|c| c.1.as_str()).collect();
            let final_label = labels.pop().unwrap_or_default();
            let joined = if labels.is_empty() {
                final_label.to_owned()
            } else {
                format!("{} and {final_label}", labels.join(", "))
            };
            format!("updated {} details: {joined}", many.len())
        }
    };
    let details = changes
        .iter()
        .map(|(field, label, from, to)| {
            json!({"field": field, "label": label, "from": from, "to": to})
        })
        .collect::<Vec<_>>();
    Some((said, json!({"changes": details})))
}

type Placement = Option<(Option<String>, Option<String>)>;

/// Writes what the request changed; a former student given a class is a student again.
async fn write_changes(
    conn: &mut PgConnection,
    id: &str,
    input: &StudentInput,
    place: &Placement,
    returns: bool,
) -> Result<(), AppError> {
    let number = input.admission_number.clone().unwrap_or(None);
    let result = sqlx::query(
        "update student set
            first_name = coalesce($2, first_name),
            last_name = coalesce($3, last_name),
            admission_number = case when $4 then $5 else admission_number end,
            gender = case when $6 then $7 else gender end,
            date_of_birth = case when $8 then $9::date else date_of_birth end,
            admission_date = case when $10 then $11::date else admission_date end,
            address = coalesce($12, address),
            class_id = case when $13 then $14 else class_id end,
            section_id = case when $13 then $15 else section_id end,
            status = case when $16 then 'active' else status end,
            updated_at = now() at time zone 'utc'
          where id = $1",
    )
    .bind(id)
    .bind(&input.first_name)
    .bind(&input.last_name)
    .bind(input.admission_number.is_some())
    .bind(&number)
    .bind(input.gender.is_some())
    .bind(input.gender.unwrap_or(None))
    .bind(input.date_of_birth.is_some())
    .bind(input.date_of_birth.clone().unwrap_or(None))
    .bind(input.admission_date.is_some())
    .bind(input.admission_date.clone().unwrap_or(None))
    .bind(&input.address)
    .bind(place.is_some())
    .bind(place.as_ref().and_then(|p| p.0.clone()))
    .bind(place.as_ref().and_then(|p| p.1.clone()))
    .bind(returns)
    .execute(conn)
    .await;
    result
        .map(drop)
        .map_err(|error| conflict(error, number.as_deref()))
}

/// Change a student's details or class.
#[utoipa::path(
    patch,
    path = "/v1/students/{id}",
    tag = "students",
    params(("id" = String, Path, description = "The student")),
    request_body(content = Value, description = "Any of the fields of a new student"),
    responses(
        (status = 200, body = StudentEnvelope),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "The admission number is taken", body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(super) async fn update(
    State(state): State<AppState>,
    access: Permitted<StudentsEdit>,
    Path(id): Path<String>,
    JsonBody(body): JsonBody,
) -> Result<Json<StudentEnvelope>, AppError> {
    record_id(&id)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    model::find(conn, &access.workspace_id, &id, true).await?;
    let before = model::get(conn, &access.workspace_id, &id).await?;
    let input = input::student(&body, false, this_year(conn).await?)?;
    let current = (
        before.summary.class_id.clone(),
        before.summary.section_id.clone(),
    );
    let place = placement(conn, &access.workspace_id, &input, Some(current)).await?;
    let anything = place.is_some()
        || input.first_name.is_some()
        || input.last_name.is_some()
        || input.admission_number.is_some()
        || input.gender.is_some()
        || input.date_of_birth.is_some()
        || input.admission_date.is_some()
        || input.address.is_some();
    if !anything {
        return Ok(Json(StudentEnvelope { student: before }));
    }
    let returns =
        before.summary.status == "former" && place.as_ref().is_some_and(|p| p.0.is_some());
    write_changes(conn, &id, &input, &place, returns).await?;
    let after = model::get(conn, &access.workspace_id, &id).await?;
    outbox::enqueue(
        conn,
        &NewEvent {
            workspace_id: &access.workspace_id,
            topic: "student.updated",
            aggregate_type: "student",
            aggregate_id: &id,
            payload: &json!({"sourcedId": id}),
        },
    )
    .await?;
    if let Some((summary, details)) = describe(&before, &after) {
        activity::log(
            conn,
            &access,
            &Entry {
                target_type: "student",
                target_id: &id,
                kind: "student.updated",
                summary,
                details,
            },
        )
        .await?;
    }
    tx.commit().await?;
    Ok(Json(StudentEnvelope { student: after }))
}
