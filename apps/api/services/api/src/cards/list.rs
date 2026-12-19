//! Reading the cards: the list, one card, and the people a card can be made for.

use axum::{
    Json,
    extract::{Path, State},
};
use domain_campus::cards::{CARD_LIMITS, card_label};
use domain_core::names::full_name;
use persistence::tenant::TenantTx;
use serde::Serialize;
use sqlx::FromRow;
use utoipa::ToSchema;

use super::{
    input,
    model::{CREDENTIAL_SELECT, CardCredential, CredentialRow, credential, credentials},
    policy::CardsView,
};
use crate::{
    error::AppError,
    extract::access::Permitted,
    http::{Page, PageBounds, Params, like_pattern, record_id, search_text},
    shared::workspace_now,
    state::AppState,
};

/// A page of cards.
#[derive(Debug, Serialize, ToSchema)]
pub struct CardList {
    /// Cards, newest first.
    pub cards: Vec<CardCredential>,
    /// How many match in all.
    pub total: i64,
}

/// The card a person holds now.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct HeldCard {
    /// The card.
    pub id: String,
    /// Its number.
    pub number: i32,
    /// The number as printed.
    pub label: String,
}

/// A student or member of staff a card can be made for.
#[derive(Debug, Serialize, ToSchema)]
pub struct CardHolder {
    /// `student` or `staff`.
    pub kind: &'static str,
    /// Their id.
    pub id: String,
    /// Their name.
    pub name: String,
    /// Admission number or employee ID.
    pub number: String,
    /// Class or designation.
    pub group: String,
    /// The card they hold now, if any.
    pub card: Option<HeldCard>,
}

/// The people a search found.
#[derive(Debug, Serialize, ToSchema)]
pub struct CardHolderList {
    /// Students first, then staff, each by name.
    pub holders: Vec<CardHolder>,
}

/// Cards, newest first, searched by holder or number and filtered by where they stand.
#[utoipa::path(
    get,
    path = "/v1/cards",
    tag = "cards",
    params(
        ("q" = Option<String>, Query, description = "Part of a holder's name or number, or a card number"),
        ("state" = Option<String>, Query, description = "active, upcoming, expired or revoked"),
        ("holder" = Option<String>, Query, description = "student or staff"),
        ("limit" = Option<i64>, Query, description = "1 to 200, default 100"),
        ("offset" = Option<i64>, Query, description = "Rows to skip"),
    ),
    responses(
        (status = 200, body = CardList),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(super) async fn list(
    State(state): State<AppState>,
    access: Permitted<CardsView>,
    params: Params,
) -> Result<Json<CardList>, AppError> {
    let query = input::query(&params, input::cards_query)?;
    let page = Page::read(
        params.get("limit"),
        params.get("offset"),
        PageBounds::default(),
    );
    let text = search_text(query.text("q"));
    let pattern = (!text.is_empty()).then(|| like_pattern(&text));
    let number: Option<i32> =
        (text.len() <= 9 && !text.is_empty() && text.bytes().all(|b| b.is_ascii_digit()))
            .then(|| text.parse().ok())
            .flatten();
    let filter = "c.workspace_id = $1
        and ($3::text is null or case $3
              when 'active' then c.status = 'active' and c.valid_from <= $2::date and c.valid_until >= $2::date
              when 'upcoming' then c.status = 'active' and c.valid_from > $2::date
              when 'expired' then c.status = 'active' and c.valid_until < $2::date
              when 'revoked' then c.status = 'revoked'
            end)
        and ($4::text is null or c.holder_kind = $4)
        and ($5::text is null or lower(c.holder_name) like $5 or lower(c.holder_number) like $5
             or ($6::int is not null and c.number = $6))";
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let today = workspace_now::today(conn, &access.workspace_id).await?;
    let rows: Vec<CredentialRow> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "{CREDENTIAL_SELECT} where {filter} order by c.number desc limit $7 offset $8"
    )))
    .bind(&access.workspace_id)
    .bind(&today)
    .bind(query.text("state"))
    .bind(query.text("holder"))
    .bind(&pattern)
    .bind(number)
    .bind(page.limit)
    .bind(page.offset)
    .fetch_all(&mut *conn)
    .await?;
    let total = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
        "select count(*) from card_credential c where {filter}"
    )))
    .bind(&access.workspace_id)
    .bind(&today)
    .bind(query.text("state"))
    .bind(query.text("holder"))
    .bind(&pattern)
    .bind(number)
    .fetch_one(&mut *conn)
    .await?;
    let cards = credentials(conn, rows, &today).await?;
    Ok(Json(CardList { cards, total }))
}

/// One card, with the zones it opens.
#[utoipa::path(
    get,
    path = "/v1/cards/{id}",
    tag = "cards",
    params(("id" = String, Path, description = "The card")),
    responses(
        (status = 200, body = CardCredential),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(super) async fn one(
    State(state): State<AppState>,
    access: Permitted<CardsView>,
    Path(id): Path<String>,
) -> Result<Json<CardCredential>, AppError> {
    record_id(&id)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let today = workspace_now::today(conn, &access.workspace_id).await?;
    Ok(Json(
        credential(conn, &access.workspace_id, &id, &today).await?,
    ))
}

#[derive(FromRow)]
struct Found {
    id: String,
    first_name: String,
    last_name: String,
    number: Option<String>,
    group: String,
}

/// Finds students and staff to make a card for, a few letters at a time, each with the card they
/// hold now. A search needs a few letters and answers with a handful, so the register cannot be
/// browsed from here.
#[utoipa::path(
    get,
    path = "/v1/cards/holders",
    tag = "cards",
    params(("q" = Option<String>, Query, description = "Part of a name or number: at least 2 letters, at most 80 characters")),
    responses(
        (status = 200, body = CardHolderList),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(super) async fn holders(
    State(state): State<AppState>,
    access: Permitted<CardsView>,
    params: Params,
) -> Result<Json<CardHolderList>, AppError> {
    let query = input::query(&params, input::holders_query)?;
    let text = search_text(query.text("q"));
    if text.encode_utf16().count() < CARD_LIMITS.lookup_min {
        return Ok(Json(CardHolderList {
            holders: Vec::new(),
        }));
    }
    let like = like_pattern(&text);
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let students: Vec<Found> = sqlx::query_as(
        "select s.id, s.first_name, s.last_name, s.admission_number as number, coalesce(c.name, '') as \"group\"
           from student s left join school_class c on c.id = s.class_id
          where s.workspace_id = $1 and s.status = 'active'
            and (lower(concat_ws(' ', s.first_name, s.last_name)) like $2
                 or lower(coalesce(s.admission_number, '')) like $2)
          order by s.first_name, s.last_name, s.id limit $3",
    )
    .bind(&access.workspace_id)
    .bind(&like)
    .bind(CARD_LIMITS.lookup_max)
    .fetch_all(&mut *conn)
    .await?;
    let staff: Vec<Found> = sqlx::query_as(
        "select m.id, m.first_name, m.last_name, m.employee_id as number,
                case when m.designation <> '' then m.designation else m.department end as \"group\"
           from staff_member m
          where m.workspace_id = $1 and m.status <> 'left'
            and (lower(concat_ws(' ', m.first_name, m.last_name)) like $2
                 or lower(coalesce(m.employee_id, '')) like $2)
          order by m.first_name, m.id limit $3",
    )
    .bind(&access.workspace_id)
    .bind(&like)
    .bind(CARD_LIMITS.lookup_max)
    .fetch_all(&mut *conn)
    .await?;
    let ids: Vec<&str> = students
        .iter()
        .chain(staff.iter())
        .map(|f| f.id.as_str())
        .collect();
    let held: Vec<(String, i32, String)> = sqlx::query_as(
        "select coalesce(student_id, staff_id), number, id from card_credential
          where workspace_id = $1 and status = 'active' and (student_id = any($2) or staff_id = any($2))",
    )
    .bind(&access.workspace_id)
    .bind(&ids)
    .fetch_all(conn)
    .await?;
    let card_of = |holder: &str| {
        held.iter()
            .find(|(who, _, _)| who == holder)
            .map(|(_, number, id)| HeldCard {
                id: id.clone(),
                number: *number,
                label: card_label(i64::from(*number)),
            })
    };
    let holder = |kind: &'static str, one: &Found| CardHolder {
        kind,
        id: one.id.clone(),
        name: full_name(&one.first_name, Some(&one.last_name)),
        number: one.number.clone().unwrap_or_default(),
        group: one.group.clone(),
        card: card_of(&one.id),
    };
    let holders = students
        .iter()
        .map(|one| holder("student", one))
        .chain(staff.iter().map(|one| holder("staff", one)))
        .collect();
    Ok(Json(CardHolderList { holders }))
}
