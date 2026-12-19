//! The roster, shaped after `OneRoster` 1.2 Rostering, for systems that hold a key. Reading only.
//!
//! These routes carry no session. The key decides: it names the institution and what may be read
//! (`auth`), and what it may see is decided here, once, from its scopes: `users` lists only the
//! kinds of people it was given, and `students` or `teachers` refuse a key without the scope for
//! them. Errors are answered in the standard's own form (`error`).

mod auth;
mod error;
mod query;
mod resource;
mod shape;
mod sources;

use axum::{
    Json,
    extract::{Path, State},
    http::{HeaderMap, HeaderValue, Uri},
    response::{IntoResponse, Response},
};
use domain_operations::integrations::roster::read_filter;
use persistence::tenant::TenantTx;
use serde_json::{Map, Value};
use utoipa_axum::{router::OpenApiRouter, routes};

use self::{
    auth::authenticate,
    error::{RosterError, nothing_there},
    query::{next_link, pairs},
    resource::Resource,
};
use super::{env::Settings, input};
use crate::{
    http::{Page, PageBounds},
    state::AppState,
};

/// How `OneRoster` pages: 100 by default, 1,000 at the most.
const PAGE: PageBounds = PageBounds {
    size: 100,
    max: 1000,
};

async fn list(
    state: &AppState,
    headers: &HeaderMap,
    uri: &Uri,
    resource: Resource,
) -> Result<Response, RosterError> {
    let client = authenticate(state, headers, resource.scopes()).await?;
    // A repeated parameter keeps its last value, as a query string is read everywhere else.
    let query: Map<String, Value> = pairs(uri)
        .into_iter()
        .map(|(k, v)| (k, Value::String(v)))
        .collect();
    let said = |name: &str| query.get(name).and_then(Value::as_str);
    input::roster_query(&Value::Object(query.clone()))?;
    let page = Page::read(said("limit"), said("offset"), PAGE);
    let filter = read_filter(said("filter"))
        .map_err(|m| RosterError(api_contract::ApiError::invalid(m).into()))?;
    let sources = resource.sources(&client);
    if sources.is_empty() {
        return Err(RosterError(
            api_contract::ApiError::Forbidden("That key was not given access to this.".to_owned())
                .into(),
        ));
    }
    let base = Settings::from_env().roster_base();
    let mut tx = TenantTx::begin(&state.pool, &client.workspace_id).await?;
    let conn = tx.conn();
    let mut counts = Vec::new();
    for source in &sources {
        counts.push(sources::count(conn, *source, &client.workspace_id, &filter).await?);
    }
    let (mut rows, mut skipped) = (Vec::new(), 0_i64);
    for (source, size) in sources.iter().zip(&counts) {
        let start = (page.offset - skipped).max(0);
        skipped += size;
        let room = page.limit - i64::try_from(rows.len()).unwrap_or(0);
        if room <= 0 || start >= *size {
            continue;
        }
        rows.extend(
            sources::page(
                conn,
                *source,
                &client.workspace_id,
                &base,
                &filter,
                (start, room),
            )
            .await?,
        );
    }
    let total: i64 = counts.iter().sum();
    let link = next_link(resource, uri, rows.len(), page.offset, page.limit, total);
    let mut body = Map::new();
    body.insert(resource.listed_under().to_owned(), Value::Array(rows));
    let mut response = Json(Value::Object(body)).into_response();
    response
        .headers_mut()
        .insert("x-total-count", HeaderValue::from(total));
    if let Some(link) =
        link.and_then(|l| HeaderValue::from_str(&format!("<{l}>; rel=\"next\"")).ok())
    {
        response.headers_mut().insert("link", link);
    }
    Ok(response)
}

async fn single(
    state: &AppState,
    headers: &HeaderMap,
    resource: Resource,
    id: &str,
) -> Result<Json<Value>, RosterError> {
    let client = authenticate(state, headers, resource.scopes()).await?;
    let base = Settings::from_env().roster_base();
    let mut tx = TenantTx::begin(&state.pool, &client.workspace_id).await?;
    let conn = tx.conn();
    for source in resource.sources(&client) {
        if let Some(row) = sources::one(conn, source, &client.workspace_id, &base, id).await? {
            let mut body = Map::new();
            body.insert(resource.singular().to_owned(), row);
            return Ok(Json(Value::Object(body)));
        }
    }
    Err(nothing_there())
}

macro_rules! listing {
    ($(#[$doc:meta])* $name:ident, $path:literal, $resource:expr) => {
        $(#[$doc])*
        ///
        /// Public: no session, the `Authorization: Bearer <key>` header decides (`Delegated`).
        #[utoipa::path(
            get,
            path = $path,
            tag = "roster",
            params(
                ("limit" = Option<i64>, Query, description = "1 or more, at most 1000, default 100"),
                ("offset" = Option<i64>, Query, description = "Records to skip"),
                ("filter" = Option<String>, Query, description = "dateLastModified and status, joined with AND"),
            ),
            responses(
                (status = 200, description = "The records, under the standard's own key; the total is in x-total-count", body = Value),
                (status = 400, content((Value = "application/json"), (api_contract::Problem = "application/problem+json"))),
                (status = 401, content((Value = "application/json"), (api_contract::Problem = "application/problem+json"))),
                (status = 403, content((Value = "application/json"), (api_contract::Problem = "application/problem+json"))),
            )
        )]
        pub(super) async fn $name(
            State(state): State<AppState>,
            headers: HeaderMap,
            uri: Uri,
        ) -> Result<Response, RosterError> {
            list(&state, &headers, &uri, $resource).await
        }
    };
}

macro_rules! single {
    ($(#[$doc:meta])* $name:ident, $path:literal, $resource:expr) => {
        $(#[$doc])*
        ///
        /// Public: no session, the `Authorization: Bearer <key>` header decides (`Delegated`).
        #[utoipa::path(
            get,
            path = $path,
            tag = "roster",
            params(("id" = String, Path, description = "The record's sourcedId")),
            responses(
                (status = 200, description = "The record, under the standard's own key", body = Value),
                (status = 401, content((Value = "application/json"), (api_contract::Problem = "application/problem+json"))),
                (status = 403, content((Value = "application/json"), (api_contract::Problem = "application/problem+json"))),
                (status = 404, content((Value = "application/json"), (api_contract::Problem = "application/problem+json"))),
            )
        )]
        pub(super) async fn $name(
            State(state): State<AppState>,
            headers: HeaderMap,
            Path(id): Path<String>,
        ) -> Result<Json<Value>, RosterError> {
            single(&state, &headers, $resource, &id).await
        }
    };
}

listing!(
    /// The institution.
    orgs,
    "/ims/oneroster/rostering/v1p2/orgs",
    Resource::Orgs
);
listing!(
    /// The institution, listed as a school.
    schools,
    "/ims/oneroster/rostering/v1p2/schools",
    Resource::Schools
);
listing!(
    /// Academic years and their terms.
    sessions,
    "/ims/oneroster/rostering/v1p2/academicSessions",
    Resource::AcademicSessions
);
listing!(
    /// Classes.
    classes,
    "/ims/oneroster/rostering/v1p2/classes",
    Resource::Classes
);
listing!(
    /// Which student is enrolled in which class.
    enrollments,
    "/ims/oneroster/rostering/v1p2/enrollments",
    Resource::Enrollments
);
listing!(
    /// Every person the key may read: students, guardians and staff.
    users,
    "/ims/oneroster/rostering/v1p2/users",
    Resource::Users
);
listing!(
    /// Students.
    students,
    "/ims/oneroster/rostering/v1p2/students",
    Resource::Students
);
listing!(
    /// Staff who teach.
    teachers,
    "/ims/oneroster/rostering/v1p2/teachers",
    Resource::Teachers
);
single!(
    /// The institution.
    org,
    "/ims/oneroster/rostering/v1p2/orgs/{id}",
    Resource::Orgs
);
single!(
    /// One academic year or term.
    session,
    "/ims/oneroster/rostering/v1p2/academicSessions/{id}",
    Resource::AcademicSessions
);
single!(
    /// One class.
    one_class,
    "/ims/oneroster/rostering/v1p2/classes/{id}",
    Resource::Classes
);
single!(
    /// One enrolment.
    enrollment,
    "/ims/oneroster/rostering/v1p2/enrollments/{id}",
    Resource::Enrollments
);
single!(
    /// One person the key may read.
    user,
    "/ims/oneroster/rostering/v1p2/users/{id}",
    Resource::Users
);

/// The roster routes.
pub fn routes() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(orgs))
        .routes(routes!(schools))
        .routes(routes!(sessions))
        .routes(routes!(classes))
        .routes(routes!(enrollments))
        .routes(routes!(users))
        .routes(routes!(students))
        .routes(routes!(teachers))
        .routes(routes!(org))
        .routes(routes!(session))
        .routes(routes!(one_class))
        .routes(routes!(enrollment))
        .routes(routes!(user))
}
