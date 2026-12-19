//! `GET /v1/search`: one box over the people and classes the caller may already see.
//!
//! The institution and the caller come from the session. Each kind is searched only when the role
//! holds the permission that lists it, so a hit is never more than the list would have shown; the
//! query is bounded in length, the answer in size, and what a hit holds is the little a register
//! shows (a name and a number), never a medical or safeguarding record.

use api_contract::ApiError;
use axum::{
    Json,
    extract::{Query, State},
};
use persistence::tenant::TenantTx;
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use utoipa::ToSchema;
use utoipa_axum::{router::OpenApiRouter, routes};

use crate::{
    error::AppError,
    extract::kinds::Member,
    http::{like_pattern, search_text},
    state::AppState,
};

/// The most hits one request returns, across kinds.
const LIMIT_MAX: i64 = 50;
const LIMIT_DEFAULT: i64 = 20;
const QUERY_MIN: usize = 2;

/// One hit.
#[derive(Debug, Serialize, FromRow, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct SearchHit {
    /// `student`, `staff` or `class`.
    pub kind: String,
    /// The record's id; open it by that.
    pub id: String,
    /// What to show.
    pub title: String,
    /// A second line: an admission number, an employee id.
    pub subtitle: Option<String>,
}

/// The hits.
#[derive(Debug, Serialize, ToSchema)]
pub struct SearchResults {
    /// Best first within each kind, kinds in the order asked.
    pub hits: Vec<SearchHit>,
}

#[derive(Debug, Deserialize)]
struct SearchQuery {
    q: Option<String>,
    kinds: Option<String>,
    limit: Option<i64>,
}

const STUDENTS: &str = "select 'student' as kind, id, first_name || ' ' || last_name as title, admission_number as subtitle
    from student where workspace_id = $1
     and lower(first_name || ' ' || last_name || ' ' || coalesce(admission_number, '')) like $2
   order by first_name, last_name, id limit $3";
const STAFF: &str =
    "select 'staff' as kind, id, first_name || ' ' || last_name as title, employee_id as subtitle
    from staff_member where workspace_id = $1
     and lower(first_name || ' ' || last_name || ' ' || coalesce(employee_id, '')) like $2
   order by first_name, last_name, id limit $3";
const CLASSES: &str = "select 'class' as kind, id, name as title, null::text as subtitle
    from school_class where workspace_id = $1 and lower(name) like $2
   order by position, name, id limit $3";

/// What each kind needs the caller's role to hold.
fn allowed(role: &str, kind: &str) -> bool {
    match kind {
        "student" | "class" => authz::roles::can(role, "students.view"),
        "staff" => authz::roles::can(role, "staff.view"),
        _ => false,
    }
}

/// People and classes whose name or number contains the text.
#[utoipa::path(
    get,
    path = "/v1/search",
    tag = "search",
    params(
        ("q" = String, Query, description = "At least 2 and at most 80 characters"),
        ("kinds" = Option<String>, Query, description = "Comma separated: student, staff, class. All the caller may see when left out"),
        ("limit" = Option<i64>, Query, description = "At most 50; 20 when left out"),
    ),
    responses(
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 200, body = SearchResults),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
async fn search(
    State(state): State<AppState>,
    Member(access): Member,
    Query(query): Query<SearchQuery>,
) -> Result<Json<SearchResults>, AppError> {
    let text = search_text(query.q.as_deref());
    if text.chars().count() < QUERY_MIN {
        return Err(ApiError::invalid("Type at least 2 characters to search.").into());
    }
    let limit = query.limit.unwrap_or(LIMIT_DEFAULT).clamp(1, LIMIT_MAX);
    let wanted: Vec<&str> = query.kinds.as_deref().map_or_else(
        || vec!["student", "staff", "class"],
        |k| k.split(',').map(str::trim).collect(),
    );
    if wanted
        .iter()
        .any(|kind| !matches!(*kind, "student" | "staff" | "class"))
    {
        return Err(ApiError::invalid("Search students, staff or classes.").into());
    }
    let pattern = like_pattern(&text);
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let mut hits = Vec::new();
    for kind in wanted {
        if !allowed(&access.role, kind) || i64::try_from(hits.len()).unwrap_or(LIMIT_MAX) >= limit {
            continue;
        }
        let sql = match kind {
            "student" => STUDENTS,
            "staff" => STAFF,
            _ => CLASSES,
        };
        let room = limit - i64::try_from(hits.len()).unwrap_or(0);
        let mut found: Vec<SearchHit> = sqlx::query_as(sql)
            .bind(&access.workspace_id)
            .bind(&pattern)
            .bind(room)
            .fetch_all(tx.conn())
            .await?;
        hits.append(&mut found);
    }
    tx.commit().await?;
    Ok(Json(SearchResults { hits }))
}

/// The search route.
pub fn routes() -> OpenApiRouter<AppState> {
    OpenApiRouter::new().routes(routes!(search))
}

#[cfg(test)]
mod tests {
    use super::allowed;

    #[test]
    fn a_kind_is_searched_only_for_a_role_that_may_list_it() {
        assert!(allowed("owner", "student"));
        assert!(!allowed("owner", "unknown"));
        assert!(!allowed("nobody-role", "student"));
    }
}
