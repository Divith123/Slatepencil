//! Changing a charge, giving a concession on it, and removing one nobody has paid.

use api_contract::ApiError;
use axum::{
    Json,
    extract::{Path, State},
};
use persistence::tenant::TenantTx;
use serde::Serialize;
use utoipa::ToSchema;

use crate::fees::{
    FeesDelete, FeesEdit,
    billing::ledger::{CHARGE_COLUMNS, LedgerCharge},
    payments::steps,
    request::fields::{
        NOTE_MAX, loose_text, parse_discount, read_amount, read_due_date, read_name,
    },
    request::kit::Kept,
};
use crate::{
    error::AppError,
    extract::access::Permitted,
    http::{Done, JsonBody, record_id},
    scholarships::awarding::application::{assert_not_funded, release_charge},
    state::AppState,
};

const NOT_FOUND: &str = "That charge was not found.";

/// A charge wrapped as the legacy API wrapped it.
#[derive(Debug, Serialize, ToSchema)]
pub struct ChargeEnvelope {
    /// The charge.
    pub charge: LedgerCharge,
}

struct Current {
    amount: i64,
    discount: i64,
    paid: i64,
}

/// Holds the charge as a payment holds a student's charges, then reads what it stands at: a payment
/// cannot settle against the old amount while this one cuts it below what is paid.
async fn lock_charge(
    conn: &mut sqlx::PgConnection,
    workspace: &str,
    id: &str,
) -> Result<Current, AppError> {
    sqlx::query_scalar::<_, String>(
        "select id from fee_charge where id = $1 and workspace_id = $2 for update",
    )
    .bind(id)
    .bind(workspace)
    .fetch_optional(&mut *conn)
    .await?
    .ok_or_else(|| ApiError::not_found(NOT_FOUND))?;
    let (amount, discount, paid): (i64, i64, i64) = sqlx::query_as(
        "select c.amount, c.discount,
                coalesce((select sum(l.amount) from fee_payment_line l join fee_payment p on p.id = l.payment_id
                           where l.charge_id = c.id and p.voided_at is null), 0)::bigint
           from fee_charge c where c.id = $1",
    )
    .bind(id)
    .fetch_one(conn)
    .await?;
    Ok(Current {
        amount,
        discount,
        paid,
    })
}

/// What a request changes on a charge, once it has passed every rule.
struct Change {
    name: Option<String>,
    due_date: Option<String>,
    amount: Option<i64>,
    discount: Option<i64>,
    note: Option<String>,
}

fn change_of(kept: &Kept, current: &Current) -> Result<Change, ApiError> {
    let sent = |name: &str| kept.get(name).is_some();
    let name = sent("name")
        .then(|| read_name(kept.get("name"), "charge"))
        .transpose()?;
    let due_date = sent("dueDate")
        .then(|| read_due_date(kept.get("dueDate")))
        .transpose()?;
    let amount = sent("amount")
        .then(|| read_amount(kept.get("amount")))
        .transpose()?;
    let discount = if sent("discount") {
        Some(
            parse_discount(kept.get("discount"))
                .ok_or_else(|| ApiError::invalid("Enter the discount as an amount."))?,
        )
    } else {
        None
    };
    let mut note = sent("discountNote").then(|| loose_text(kept.get("discountNote"), NOTE_MAX));
    let (total, off) = (
        amount.unwrap_or(current.amount),
        discount.unwrap_or(current.discount),
    );
    if off > total {
        return Err(ApiError::invalid(
            "The discount cannot be more than the amount.",
        ));
    }
    if total - off < current.paid {
        return Err(ApiError::invalid(
            "Payments already recorded cover more than that. Void a payment first, or keep the amount.",
        ));
    }
    if off == 0 {
        note = Some(String::new());
    }
    Ok(Change {
        name,
        due_date,
        amount,
        discount,
        note,
    })
}

/// Change a charge, or give a concession on it. A charge a scholarship takes money off keeps its
/// amount and concession until the award is taken back.
#[utoipa::path(
    patch,
    path = "/v1/fees/charges/{id}",
    tag = "fees",
    params(("id" = String, Path, description = "The charge")),
    request_body(content = Value, description = "name?, amount?, dueDate?, discount?, discountNote?"),
    responses(
        (status = 200, body = ChargeEnvelope),
        (status = 400, description = "A rule the caller can fix, including a cut below what is already paid", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "A scholarship takes money off this charge", body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::fees) async fn update(
    State(state): State<AppState>,
    access: Permitted<FeesEdit>,
    Path(id): Path<String>,
    JsonBody(body): JsonBody,
) -> Result<Json<ChargeEnvelope>, AppError> {
    record_id(&id)?;
    let kept = crate::fees::request::dto::charge_changes(&body)?;
    let workspace = access.workspace_id.as_str();
    let mut tx = TenantTx::begin(&state.pool, workspace).await?;
    let conn = tx.conn();
    let (_, today) = steps::settings(conn, workspace).await?;
    let current = lock_charge(conn, workspace, &id).await?;
    if ["amount", "discount", "discountNote"]
        .iter()
        .any(|name| kept.get(name).is_some())
    {
        assert_not_funded(conn, &id).await?;
    }
    let edit = change_of(&kept, &current)?;
    if edit.name.is_some()
        || edit.due_date.is_some()
        || edit.amount.is_some()
        || edit.discount.is_some()
        || edit.note.is_some()
    {
        sqlx::query(
            "update fee_charge set name = coalesce($2, name), due_date = coalesce($3::date, due_date),
                    amount = coalesce($4, amount), discount = coalesce($5, discount),
                    discount_note = coalesce($6, discount_note), updated_at = now() at time zone 'utc'
              where id = $1",
        )
        .bind(&id)
        .bind(&edit.name)
        .bind(&edit.due_date)
        .bind(edit.amount)
        .bind(edit.discount)
        .bind(&edit.note)
        .execute(&mut *conn)
        .await?;
    }
    let charge: LedgerCharge = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select {CHARGE_COLUMNS} from fee_charge c where c.id = $1 and c.workspace_id = $2"
    )))
    .bind(&id)
    .bind(workspace)
    .fetch_one(&mut *conn)
    .await?;
    crate::ledger::charges_changed(conn, &access, crate::ledger::Scope::Charge(&id)).await?;
    tx.commit().await?;
    Ok(Json(ChargeEnvelope {
        charge: charge.judged(&today),
    }))
}

/// Remove a charge nobody has paid against. A scholarship on it is let go, and its history stays.
#[utoipa::path(
    delete,
    path = "/v1/fees/charges/{id}",
    tag = "fees",
    params(("id" = String, Path, description = "The charge")),
    responses(
        (status = 200, body = Done),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "Payments are recorded against it", body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::fees) async fn remove(
    State(state): State<AppState>,
    access: Permitted<FeesDelete>,
    Path(id): Path<String>,
) -> Result<Json<Done>, AppError> {
    record_id(&id)?;
    let workspace = access.workspace_id.as_str();
    let mut tx = TenantTx::begin(&state.pool, workspace).await?;
    let conn = tx.conn();
    let current = lock_charge(conn, workspace, &id).await?;
    if current.paid > 0 {
        return Err(ApiError::conflict(
            "charge-paid",
            "Payments are recorded against this charge. Void them before removing it.",
        )
        .into());
    }
    let awards = crate::ledger::awards_of_charge(conn, &access, &id).await?;
    release_charge(conn, &id).await?;
    sqlx::query("delete from fee_charge where id = $1")
        .bind(&id)
        .execute(&mut *conn)
        .await?;
    crate::ledger::charges_removed(conn, &access, std::slice::from_ref(&id), &awards).await?;
    tx.commit().await?;
    Ok(Json(Done::ok()))
}
