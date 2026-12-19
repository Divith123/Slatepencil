//! The router and the layers around it.

use std::time::Duration;

use axum::{
    Json, Router,
    extract::{DefaultBodyLimit, Request, State},
    middleware,
    routing::{any, get},
};
use http::{HeaderName, HeaderValue, StatusCode};
use tower_http::{
    catch_panic::CatchPanicLayer, set_header::SetResponseHeaderLayer, timeout::TimeoutLayer,
};
use utoipa::OpenApi;
use utoipa_axum::router::OpenApiRouter;

use crate::{
    academic, calendar, classes, error::AppError, fees, library, limit, openapi::ApiDoc, routes,
    shared::trace, state::AppState, students, web,
};
use api_contract::ApiError;

/// A request body may not exceed this unless its route says otherwise (`DefaultBodyLimit::max` on
/// the route's own router: uploads, the wizard, a profile picture); a payment is a few hundred bytes.
pub const BODY_LIMIT: usize = 64 * 1024;
/// A request that runs longer than this is answered with 503 and cancelled, which rolls back its
/// transaction.
pub const REQUEST_TIMEOUT: Duration = Duration::from_secs(15);

/// The generated `OpenAPI` document and the router that implements it.
pub fn build() -> (Router<AppState>, utoipa::openapi::OpenApi) {
    let (router, api) = OpenApiRouter::with_openapi(ApiDoc::openapi())
        .merge(routes::health::routes())
        .merge(academic::routes())
        .merge(calendar::routes())
        .merge(classes::routes())
        .merge(fees::routes())
        .merge(library::routes())
        .merge(crate::ledger::routes())
        .merge(crate::accounting::routes())
        .merge(crate::admissions::routes())
        .merge(crate::ai::routes())
        .merge(crate::attendance::routes())
        .merge(crate::auth::routes())
        .merge(crate::bulk::routes())
        .merge(crate::canteen::routes())
        .merge(crate::cards::routes())
        .merge(crate::certificates::routes())
        .merge(crate::curriculum::routes())
        .merge(crate::data_records::routes())
        .merge(crate::email::routes())
        .merge(crate::events::routes())
        .merge(crate::exams::routes())
        .merge(crate::forms::routes())
        .merge(crate::gate::routes())
        .merge(crate::homework::routes())
        .merge(crate::hostel::routes())
        .merge(crate::integrations::routes())
        .merge(crate::messages::routes())
        .merge(crate::notices::routes())
        .merge(crate::onboarding::routes())
        .merge(crate::payroll::routes())
        .merge(crate::portal::routes())
        .merge(crate::profile::routes())
        .merge(crate::questions::routes())
        .merge(crate::reference::routes())
        .merge(crate::records::routes())
        .merge(crate::report_cards::routes())
        .merge(crate::requests::routes())
        .merge(crate::rollover::routes())
        .merge(crate::scholarships::routes())
        .merge(crate::search::routes())
        .merge(crate::security::routes())
        .merge(crate::staff::routes())
        .merge(crate::storage::routes())
        .merge(crate::sync::routes())
        .merge(crate::timetable::routes())
        .merge(crate::transport::routes())
        .merge(crate::workflows::routes())
        .merge(crate::workspace::routes())
        .merge(students::routes())
        .split_for_parts();
    (
        router,
        with_rate_limit_responses(with_unique_operation_ids(api)),
    )
}

/// Says on each route with a limit of its own that it can answer 429. (Every other route is held
/// to the default and can too; the API description says so once.)
fn with_rate_limit_responses(mut api: utoipa::openapi::OpenApi) -> utoipa::openapi::OpenApi {
    use utoipa::openapi::{Ref, ResponseBuilder, content::ContentBuilder};

    let refused = || {
        ResponseBuilder::new()
            .description("Too many requests of this kind from this caller; see `Retry-After`.")
            .content(
                "application/problem+json",
                ContentBuilder::new()
                    .schema(Some(Ref::from_schema_name("Problem")))
                    .build(),
            )
            .build()
    };
    for (method, path, _) in limit::ROUTES {
        if let Some(item) = api.paths.paths.get_mut(path) {
            let operation = match method {
                "GET" => item.get.as_mut(),
                "POST" => item.post.as_mut(),
                "PUT" => item.put.as_mut(),
                "PATCH" => item.patch.as_mut(),
                "DELETE" => item.delete.as_mut(),
                _ => None,
            };
            if let Some(operation) = operation {
                operation
                    .responses
                    .responses
                    .insert("429".to_owned(), refused().into());
            }
        }
    }
    api
}

/// Gives every operation an id made from its method and path (`GET /v1/students/{id}` is
/// `getStudentsById`). Handler names repeat across modules (`list`, `create`), and an `OpenAPI` client
/// generator needs ids that name one operation each.
fn with_unique_operation_ids(mut api: utoipa::openapi::OpenApi) -> utoipa::openapi::OpenApi {
    use utoipa::openapi::path::PathItem;

    fn words(path: &str) -> String {
        path.split('/')
            .filter(|segment| !segment.is_empty() && *segment != "v1")
            .map(|segment| {
                let (lead, name) = segment
                    .strip_prefix('{')
                    .and_then(|s| s.strip_suffix('}'))
                    .map_or(("", segment), |name| ("By", name));
                let mut out = String::from(lead);
                let mut upper = true;
                for c in name.chars() {
                    if c.is_ascii_alphanumeric() {
                        out.extend(if upper {
                            c.to_uppercase().next()
                        } else {
                            Some(c)
                        });
                        upper = false;
                    } else {
                        upper = true;
                    }
                }
                out
            })
            .collect()
    }

    for (path, item) in &mut api.paths.paths {
        let named = words(path);
        let PathItem {
            get,
            put,
            post,
            delete,
            options,
            head,
            patch,
            trace,
            ..
        } = item;
        for (verb, operation) in [
            ("get", get),
            ("put", put),
            ("post", post),
            ("delete", delete),
            ("options", options),
            ("head", head),
            ("patch", patch),
            ("trace", trace),
        ] {
            if let Some(operation) = operation {
                operation.operation_id = Some(if named.is_empty() {
                    format!("{verb}Root")
                } else {
                    format!("{verb}{named}")
                });
            }
        }
    }
    api
}

fn panic_response(_: Box<dyn std::any::Any + Send + 'static>) -> axum::response::Response {
    // The panic message can hold anything; it goes to the log (the default hook has printed it) and
    // the caller gets the fixed sentence.
    axum::response::IntoResponse::into_response(AppError(ApiError::Internal))
}

/// What no API route answers: a page of the single-page app when one is served, else the 404.
async fn page_or_not_found(
    State(state): State<AppState>,
    request: Request,
) -> axum::response::Response {
    web::spa::fallback(&state.web, request).await
}

/// The application, ready to serve.
pub fn app(state: AppState) -> Router {
    let (router, api) = build();
    let document = api.clone();
    router
        .route(
            "/v1/openapi.json",
            get(move || async move { Json(document.clone()) }),
        )
        .route("/reference/{*name}", get(crate::reference::datasets::get))
        .route("/api/auth", any(web::proxy::auth))
        .route("/api/auth/{*rest}", any(web::proxy::auth))
        .fallback(page_or_not_found)
        .layer(middleware::from_fn_with_state(state.clone(), limit::layer))
        .layer(middleware::from_fn_with_state(
            state.clone(),
            web::csrf::layer,
        ))
        .layer(SetResponseHeaderLayer::if_not_present(
            HeaderName::from_static("cache-control"),
            HeaderValue::from_static("no-store"),
        ))
        .layer(SetResponseHeaderLayer::overriding(
            HeaderName::from_static("x-content-type-options"),
            HeaderValue::from_static("nosniff"),
        ))
        .layer(SetResponseHeaderLayer::overriding(
            HeaderName::from_static("referrer-policy"),
            HeaderValue::from_static("no-referrer"),
        ))
        .layer(DefaultBodyLimit::max(BODY_LIMIT))
        .layer(TimeoutLayer::with_status_code(
            StatusCode::SERVICE_UNAVAILABLE,
            REQUEST_TIMEOUT,
        ))
        .layer(CatchPanicLayer::custom(panic_response))
        .layer(middleware::from_fn(trace::layer))
        .with_state(state)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn a_panic_is_answered_with_the_fixed_500_and_never_its_message() {
        let response = panic_response(Box::new("secret detail: password=hunter2"));
        assert_eq!(response.status(), StatusCode::INTERNAL_SERVER_ERROR);
        let bytes = axum::body::to_bytes(response.into_body(), 64 * 1024)
            .await
            .unwrap();
        let text = String::from_utf8(bytes.to_vec()).unwrap();
        assert!(text.contains("\"code\":\"internal\"") && !text.contains("hunter2"));
    }
}
