//! Issuing a draft: signing for the institution. The certificate is locked for the length of the
//! change, so two people pressing at once cannot issue it twice.

use api_contract::ApiError;
use axum::{
    Json,
    extract::{Path, State},
};
use domain_institution::certificates::{
    SealedContent, certificate_number, fill_certificate, long_date, missing_fields,
    missing_sentence, new_code, seal_of,
};
use persistence::tenant::TenantTx;
use serde_json::json;
use sqlx::{FromRow, PgConnection};
use uuid::Uuid;

use crate::certificates::{
    dto::CertificateEnvelope,
    issuing::holder::{Holder, holder_of},
    model::{detail, find, with_draft},
    policy::SettingsSigning,
};
use crate::{
    error::AppError,
    extract::access::Access,
    extract::access::Permitted,
    http::record_id,
    shared::activity::{self, Entry, esc},
    shared::workspace_now,
    state::AppState,
};

#[derive(FromRow)]
pub(in crate::certificates) struct Locked {
    pub(in crate::certificates) status: String,
    pub(in crate::certificates) student_id: Option<String>,
    pub(in crate::certificates) template_id: String,
    pub(in crate::certificates) kind: String,
    pub(in crate::certificates) purpose: String,
    pub(in crate::certificates) remarks: String,
    pub(in crate::certificates) replaces_id: Option<String>,
    pub(in crate::certificates) request_id: Option<String>,
    pub(in crate::certificates) title: Option<String>,
    pub(in crate::certificates) number: Option<String>,
}

#[derive(FromRow)]
struct Wording {
    prefix: String,
    archived: bool,
    version_id: String,
    title: String,
    body: String,
    signatory_name: String,
    signatory_title: String,
}

/// The certificate, held for the rest of the transaction so nobody else changes it meanwhile.
pub(in crate::certificates) async fn locked(
    conn: &mut PgConnection,
    workspace: &str,
    id: &str,
) -> Result<Locked, AppError> {
    sqlx::query_as(
        "select status, student_id, template_id, kind, purpose, remarks, replaces_id, request_id, title, number
           from certificate where id = $1 and workspace_id = $2 for update",
    )
    .bind(id)
    .bind(workspace)
    .fetch_optional(conn)
    .await?
    .ok_or_else(crate::certificates::model::missing)
}

/// 16 characters of code from 80 random bits: the bytes of a random UUID that are not its version
/// or variant.
fn code_bytes() -> [u8; 10] {
    let id = Uuid::new_v4();
    let bytes = id.as_bytes();
    let mut out = [0u8; 10];
    for (slot, at) in out.iter_mut().zip([0, 1, 2, 3, 4, 5, 9, 10, 11, 12]) {
        *slot = bytes.get(at).copied().unwrap_or_default();
    }
    out
}

/// Resolves an open request because the work it asked for was done elsewhere. It writes the same
/// line on the request's timeline a person resolving it would, and does nothing to a request that
/// is already closed.
async fn resolve_request(
    conn: &mut PgConnection,
    workspace: &str,
    request: &str,
    note: &str,
    author: &str,
) -> Result<(), sqlx::Error> {
    let closed: Option<String> = sqlx::query_scalar(
        "update service_request
            set status = 'resolved', decided_at = now() at time zone 'utc', decided_by_name = $3,
                decision_note = $4, updated_at = now() at time zone 'utc'
          where id = $1 and workspace_id = $2 and status in ('open', 'in-progress')
          returning id",
    )
    .bind(request)
    .bind(workspace)
    .bind(author)
    .bind(note)
    .fetch_optional(&mut *conn)
    .await?;
    if closed.is_none() {
        return Ok(());
    }
    sqlx::query(
        "insert into service_request_update (id, workspace_id, request_id, kind, body, author_name)
         values ($1, $2, $3, 'status', $4, $5)",
    )
    .bind(Uuid::new_v4().to_string())
    .bind(workspace)
    .bind(request)
    .bind(format!("Resolved: {note}"))
    .bind(author)
    .execute(conn)
    .await?;
    Ok(())
}

/// What a draft is issued as.
struct Drawn {
    holder: Holder,
    number: String,
    title: String,
    body: String,
    code: String,
    hash: String,
}

/// The template's current wording, if the template can still be issued from.
async fn wording_of(
    conn: &mut PgConnection,
    workspace: &str,
    template: &str,
) -> Result<Wording, AppError> {
    let wording: Wording = sqlx::query_as(
        "select t.prefix, t.archived_at is not null as archived, v.id as version_id, v.title, v.body,
                v.signatory_name, v.signatory_title
           from certificate_template t
           join certificate_template_version v on v.template_id = t.id and v.version = t.current_version
          where t.id = $1 and t.workspace_id = $2 for update of t",
    )
    .bind(template)
    .bind(workspace)
    .fetch_optional(conn)
    .await?
    .ok_or_else(|| ApiError::not_found("That template was not found."))?;
    if wording.archived {
        return Err(ApiError::conflict(
            "template-archived",
            "Its template was archived. Prepare it again from a template in use.",
        )
        .into());
    }
    Ok(wording)
}

/// Draws the certificate up from the record as it is now: the facts, the number (the next for the
/// template's prefix this year), the filled wording, the code and the hash.
async fn draw_up(
    conn: &mut PgConnection,
    access: &Access,
    (row, wording): (&Locked, &Wording),
    (student, today): (&str, &str),
) -> Result<Drawn, AppError> {
    let holder = holder_of(conn, &access.workspace_id, student)
        .await?
        .ok_or_else(|| {
            ApiError::conflict("record-removed", "The {person}'s record was removed.")
        })?;
    let mut values = with_draft(holder.values.clone(), &row.purpose, &row.remarks);
    values.set("issuedOn", long_date(today));
    let mut probe = values.clone();
    probe.set("number", "given below");
    let missing = missing_fields(&format!("{}\n{}", wording.title, wording.body), &probe);
    if !missing.is_empty() {
        return Err(ApiError::invalid(missing_sentence(&missing)).into());
    }
    let year: i32 = today
        .get(..4)
        .and_then(|y| y.parse().ok())
        .unwrap_or_default();
    let last: i32 = sqlx::query_scalar(
        "insert into certificate_counter (workspace_id, prefix, year, last) values ($1, $2, $3, 1)
         on conflict (workspace_id, prefix, year) do update set last = certificate_counter.last + 1
         returning last",
    )
    .bind(&access.workspace_id)
    .bind(&wording.prefix)
    .bind(year)
    .fetch_one(conn)
    .await?;
    let number = certificate_number(&wording.prefix, year, last);
    values.set("number", number.as_str());
    let title = fill_certificate(&wording.title, &values);
    let body = fill_certificate(&wording.body, &values);
    let code = new_code(code_bytes());
    let hash = seal_of(&SealedContent {
        workspace_id: &access.workspace_id,
        number: &number,
        kind: &row.kind,
        title: &title,
        body: &body,
        student_name: &holder.name,
        issued_on: today,
        signatory_name: &wording.signatory_name,
        signatory_title: &wording.signatory_title,
        template_version_id: &wording.version_id,
        verification_code: &code,
    });
    Ok(Drawn {
        holder,
        number,
        title,
        body,
        code,
        hash,
    })
}

/// Writes the issued certificate; revokes the one it replaces and resolves the request it answers.
/// Returns the number of the certificate replaced, if there was one.
async fn write_issued(
    conn: &mut PgConnection,
    access: &Access,
    (id, row, wording): (&str, &Locked, &Wording),
    (drawn, today): (&Drawn, &str),
) -> Result<Option<String>, AppError> {
    sqlx::query(
        "update certificate set status = 'issued', template_version_id = $2, student_name = $3,
                class_name = $4, number = $5, title = $6, body = $7, signatory_name = $8,
                signatory_title = $9, issued_on = $10::date, verification_code = $11, content_hash = $12,
                issued_at = now() at time zone 'utc', issued_by_name = $13, updated_at = now() at time zone 'utc'
          where id = $1",
    )
    .bind(id)
    .bind(&wording.version_id)
    .bind(&drawn.holder.name)
    .bind(&drawn.holder.class_name)
    .bind(&drawn.number)
    .bind(&drawn.title)
    .bind(&drawn.body)
    .bind(&wording.signatory_name)
    .bind(&wording.signatory_title)
    .bind(today)
    .bind(&drawn.code)
    .bind(&drawn.hash)
    .bind(&access.user.name)
    .execute(&mut *conn)
    .await?;
    let mut replaced = None;
    if let Some(prior) = &row.replaces_id {
        replaced = sqlx::query_scalar(
            "update certificate set status = 'revoked', revoked_at = now() at time zone 'utc',
                    revoked_by_name = $2, revoke_reason = $3, updated_at = now() at time zone 'utc'
              where id = $1 and status = 'issued' returning number",
        )
        .bind(prior)
        .bind(&access.user.name)
        .bind(format!("Replaced by {}", drawn.number))
        .fetch_optional(&mut *conn)
        .await?
        .flatten();
    }
    if let Some(request) = &row.request_id {
        resolve_request(
            conn,
            &access.workspace_id,
            request,
            &format!("Issued as {}.", drawn.number),
            &access.user.name,
        )
        .await?;
    }
    Ok(replaced)
}

/// Sign and issue a draft: its number, code and hash are given now. The wording is the template's
/// current version filled from the record as it is now; the number is the next for the template's
/// prefix this year. A replacement revokes the certificate it replaces in the same step, and a draft
/// made from a request resolves the request.
#[utoipa::path(
    post,
    path = "/v1/certificates/{id}/issue",
    tag = "certificates",
    params(("id" = String, Path, description = "The draft")),
    responses(
        (status = 200, body = CertificateEnvelope),
        (status = 400, description = "The record lacks a fact the wording needs", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "Already issued, its template is archived, or the person's record is gone", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::certificates) async fn issue(
    State(state): State<AppState>,
    access: Permitted<SettingsSigning>,
    Path(id): Path<String>,
) -> Result<Json<CertificateEnvelope>, AppError> {
    record_id(&id)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let today = workspace_now::today(conn, &access.workspace_id).await?;
    let row = locked(conn, &access.workspace_id, &id).await?;
    if row.status != "draft" {
        return Err(
            ApiError::conflict("already-issued", "This certificate is already issued.").into(),
        );
    }
    let Some(student) = row.student_id.as_deref() else {
        return Err(ApiError::conflict(
            "record-removed",
            "The {person}'s record was removed, so it cannot be issued.",
        )
        .into());
    };
    let wording = wording_of(conn, &access.workspace_id, &row.template_id).await?;
    let drawn = draw_up(conn, &access, (&row, &wording), (student, &today)).await?;
    let replaced = write_issued(conn, &access, (&id, &row, &wording), (&drawn, &today)).await?;
    let summary = match replaced {
        Some(prior) => format!(
            "issued {} {}, replacing {}",
            esc(&drawn.title),
            esc(&drawn.number),
            esc(&prior)
        ),
        None => format!("issued {} {}", esc(&drawn.title), esc(&drawn.number)),
    };
    activity::log(
        conn,
        &access,
        &Entry {
            target_type: "student",
            target_id: student,
            kind: "certificate.issued",
            summary,
            details: json!({"certificateId": id}),
        },
    )
    .await?;
    let issued = find(conn, &access.workspace_id, &id).await?;
    let certificate = detail(conn, &access, &issued).await?;
    tx.commit().await?;
    Ok(Json(CertificateEnvelope { certificate }))
}
