//! Who a form was sent to and where each of them stands.

use axum::{
    Json,
    extract::{Path, State},
};
use domain_operations::forms::{RecipientState, ResponseFact, asks_consent, recipient_state};
use persistence::tenant::TenantTx;
use serde::Serialize;
use sqlx::FromRow;
use utoipa::ToSchema;

use crate::forms::{
    answers::retention::purge_form,
    model::{self, ISO},
    policy::FormsView,
    request::query,
    sending::lifecycle::must_manage,
};
use crate::{
    error::AppError,
    extract::access::Permitted,
    http::{Page, PageBounds, Params, like_pattern, record_id, search_text},
    state::AppState,
};

/// Who someone is, as the lists name them.
#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct PersonRef {
    /// The student.
    pub id: String,
    /// Their name.
    pub name: String,
    /// Their admission number, or empty.
    pub admission_number: String,
    /// Their class.
    pub class_name: Option<String>,
}

/// One recipient of a form.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct Recipient {
    /// The recipient.
    pub id: String,
    /// The student it was sent for.
    pub person: PersonRef,
    /// Whether anyone holds an email address to reach them through the portal.
    pub reachable: bool,
    /// `waiting`, `answered`, `given`, `declined`, `withdrawn`, `renew` or `erased`.
    pub state: &'static str,
    /// When they answered.
    pub responded_at: Option<String>,
    /// Who answered; empty on an anonymous form.
    pub responded_by_name: String,
    /// The version they answered.
    pub version: Option<i32>,
}

/// How many recipients stand where.
#[derive(Debug, Default, Serialize, ToSchema)]
pub struct RecipientCounts {
    /// Everyone it was sent to.
    pub recipients: i64,
    /// Those someone can reach by email.
    pub reachable: i64,
    /// Those nobody can.
    pub unreachable: i64,
    /// Those who have not answered.
    pub waiting: i64,
    /// Those who have.
    pub answered: i64,
    /// Consent given.
    pub given: i64,
    /// Consent declined.
    pub declined: i64,
    /// Consent taken back.
    pub withdrawn: i64,
    /// Consent to be asked for again.
    pub renew: i64,
    /// Answers erased.
    pub erased: i64,
}

/// A page of recipients.
#[derive(Debug, Serialize, ToSchema)]
pub struct RecipientList {
    /// The recipients on this page, A to Z.
    pub recipients: Vec<Recipient>,
    /// How many match in all.
    pub total: usize,
    /// How many stand where, over everyone the search matched.
    pub counts: RecipientCounts,
}

#[derive(FromRow)]
struct Found {
    id: String,
    responded_at: Option<String>,
    person_id: String,
    first_name: String,
    last_name: String,
    admission_number: Option<String>,
    class_name: Option<String>,
    response_version: Option<i32>,
    consent: Option<String>,
    responded_by_name: Option<String>,
    reachable: bool,
}

/// A person's name as a list shows it: the first name and the last, whichever there are.
pub(in crate::forms) fn person_name(first: &str, last: &str) -> String {
    [first, last]
        .into_iter()
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

/// Where every recipient stands, and how many stand where.
fn states_of(
    found: Vec<Found>,
    row: &model::FormRow,
    asks: bool,
) -> (Vec<Recipient>, RecipientCounts) {
    let mut counts = RecipientCounts::default();
    let mut all = Vec::with_capacity(found.len());
    for one in found {
        let state = recipient_state(
            asks,
            row.anonymous,
            row.consent_version,
            one.responded_at.is_some(),
            one.response_version.map(|version| ResponseFact {
                version,
                consent: one.consent.as_deref(),
            }),
        );
        counts.recipients += 1;
        if one.reachable {
            counts.reachable += 1;
        } else {
            counts.unreachable += 1;
        }
        if state == RecipientState::Waiting {
            counts.waiting += 1;
        } else {
            counts.answered += 1;
        }
        match state {
            RecipientState::Given => counts.given += 1,
            RecipientState::Declined => counts.declined += 1,
            RecipientState::Withdrawn => counts.withdrawn += 1,
            RecipientState::Renew => counts.renew += 1,
            RecipientState::Erased => counts.erased += 1,
            RecipientState::Waiting | RecipientState::Answered => {}
        }
        all.push(Recipient {
            id: one.id,
            person: PersonRef {
                name: person_name(&one.first_name, &one.last_name),
                id: one.person_id,
                admission_number: one.admission_number.unwrap_or_default(),
                class_name: one.class_name,
            },
            reachable: one.reachable,
            state: state.as_str(),
            responded_at: one.responded_at,
            responded_by_name: if row.anonymous {
                String::new()
            } else {
                one.responded_by_name.unwrap_or_default()
            },
            version: one.response_version,
        });
    }
    (all, counts)
}

/// Who a form was sent to and where each of them stands.
#[utoipa::path(
    get,
    path = "/v1/forms/{id}/recipients",
    tag = "forms",
    params(
        ("id" = String, Path, description = "The form"),
        ("q" = Option<String>, Query, description = "Part of a name or admission number"),
        ("state" = Option<String>, Query, description = "waiting, answered, given, declined, withdrawn, renew or erased"),
        ("limit" = Option<i64>, Query, description = "1 to 200, default 100"),
        ("offset" = Option<i64>, Query, description = "Rows to skip"),
    ),
    responses(
        (status = 200, body = RecipientList),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, description = "Not its author, a reviewer, or someone who may delete forms", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::forms) async fn list(
    State(state): State<AppState>,
    access: Permitted<FormsView>,
    Path(id): Path<String>,
    params: Params,
) -> Result<Json<RecipientList>, AppError> {
    record_id(&id)?;
    let query = query::run(&params, query::recipients_query)?;
    let page = Page::read(
        params.get("limit"),
        params.get("offset"),
        PageBounds::default(),
    );
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let row = model::find_form(conn, &access.workspace_id, &id, false).await?;
    must_manage(conn, &access, &id, row.created_by_id.as_deref()).await?;
    purge_form(conn, &id).await?;
    let words = search_text(query.text("q"));
    let pattern = (!words.is_empty()).then(|| like_pattern(&words));
    let published: Option<String> = sqlx::query_scalar(
        "select consent_text from form_version where form_id = $1 and number = $2",
    )
    .bind(&id)
    .bind(row.version)
    .fetch_optional(&mut *conn)
    .await?;
    let kind = domain_operations::forms::FormKind::parse(&row.kind)
        .unwrap_or(domain_operations::forms::FormKind::Form);
    let asks = asks_consent(kind, published.as_deref().unwrap_or_default());
    let found: Vec<Found> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select r.id, to_char(r.responded_at, {ISO}) as responded_at, s.id as person_id,
                s.first_name, s.last_name, s.admission_number, c.name as class_name,
                fr.version as response_version, fr.consent, fr.responded_by_name,
                exists (select 1 from guardian g where g.student_id = s.id and trim(g.email) <> '') as reachable
           from form_recipient r
           join student s on s.id = r.student_id
           left join school_class c on c.id = s.class_id
           left join form_response fr on fr.recipient_id = r.id
          where r.form_id = $1 and s.workspace_id = $2
            and ($3::text is null or s.first_name ilike $3 or s.last_name ilike $3 or s.admission_number ilike $3)
          order by lower(s.first_name), lower(s.last_name), s.id"
    )))
    .bind(&id)
    .bind(&access.workspace_id)
    .bind(&pattern)
    .fetch_all(&mut *conn)
    .await?;
    let (mut all, counts) = states_of(found, &row, asks);
    if let Some(wanted) = query.text("state") {
        all.retain(|one| one.state == wanted);
    }
    let total = all.len();
    let from = usize::try_from(page.offset).unwrap_or(usize::MAX);
    let take = usize::try_from(page.limit).unwrap_or(usize::MAX);
    let recipients = all.into_iter().skip(from).take(take).collect();
    tx.commit().await?;
    Ok(Json(RecipientList {
        recipients,
        total,
        counts,
    }))
}
