//! Public reference catalogues and currency rates.

pub(crate) mod datasets;

use std::{
    collections::BTreeMap,
    sync::LazyLock,
    time::{Duration, Instant},
};

use axum::{Json, http::StatusCode};
use serde::{Deserialize, Serialize};
use tokio::sync::Mutex;
use utoipa::ToSchema;
use utoipa_axum::{router::OpenApiRouter, routes};

use crate::state::AppState;

/// Keyless daily USD table, used only to label plan prices.
const SOURCE: &str = "https://open.er-api.com/v6/latest/USD";
/// One upstream call an hour is plenty for a price label.
const TTL: Duration = Duration::from_hours(1);
/// A failed fetch is not retried for a minute, so an outage upstream is not a call per visitor.
const FAILURE_TTL: Duration = Duration::from_mins(1);
const TIMEOUT: Duration = Duration::from_secs(5);

/// The USD table.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct RateBook {
    /// Always `USD`.
    pub base: String,
    /// Units of each currency per dollar.
    pub rates: BTreeMap<String, f64>,
    /// When the upstream table was made.
    #[serde(rename = "asOf")]
    pub as_of: String,
}

#[derive(Deserialize)]
struct Upstream {
    result: Option<String>,
    time_last_update_utc: Option<String>,
    rates: Option<BTreeMap<String, serde_json::Value>>,
}

#[derive(Default)]
struct Cache {
    book: Option<(RateBook, Instant)>,
    failed_at: Option<Instant>,
}

static CACHE: LazyLock<Mutex<Cache>> = LazyLock::new(|| Mutex::new(Cache::default()));

fn parse(upstream: Upstream) -> Option<RateBook> {
    if upstream.result.as_deref() != Some("success") {
        return None;
    }
    let rates: BTreeMap<String, f64> = upstream
        .rates?
        .into_iter()
        .filter_map(|(code, value)| {
            let rate = value.as_f64()?;
            (rate.is_finite() && rate > 0.0).then_some((code, rate))
        })
        .collect();
    (!rates.is_empty()).then(|| RateBook {
        base: "USD".to_owned(),
        rates,
        as_of: upstream.time_last_update_utc.unwrap_or_default(),
    })
}

async fn fetch() -> Option<RateBook> {
    let client = reqwest::Client::builder()
        .timeout(TIMEOUT)
        .no_proxy()
        .build()
        .ok()?;
    let bytes = client.get(SOURCE).send().await.ok()?.bytes().await.ok()?;
    parse(serde_json::from_slice(&bytes).ok()?)
}

/// Today's currency rates against the dollar. An empty table with 503 means no rate is available,
/// so the caller shows the base price instead of an invented one.
#[utoipa::path(get, path = "/v1/reference/rates", tag = "reference", responses(
    (status = 200, body = RateBook),
    (status = 503, body = RateBook, description = "No rate is available right now."),
))]
async fn rates() -> (StatusCode, Json<RateBook>) {
    // The lock is held across the fetch on purpose: concurrent requests share one upstream call.
    let mut cache = CACHE.lock().await;
    if let Some((book, at)) = &cache.book
        && at.elapsed() < TTL
    {
        return (StatusCode::OK, Json(book.clone()));
    }
    if cache.failed_at.is_none_or(|at| at.elapsed() >= FAILURE_TTL)
        && let Some(book) = fetch().await
    {
        cache.book = Some((book.clone(), Instant::now()));
        return (StatusCode::OK, Json(book));
    }
    cache.failed_at = Some(Instant::now());
    let empty = RateBook {
        base: "USD".to_owned(),
        rates: BTreeMap::new(),
        as_of: String::new(),
    };
    (StatusCode::SERVICE_UNAVAILABLE, Json(empty))
}

/// The reference routes.
pub fn routes() -> OpenApiRouter<AppState> {
    OpenApiRouter::new().routes(routes!(rates))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn upstream(json: &str) -> Upstream {
        serde_json::from_str(json).expect("json")
    }

    #[test]
    fn keeps_only_finite_positive_numbers_and_refuses_an_unsuccessful_answer() {
        let book = parse(upstream(
            r#"{"result":"success","time_last_update_utc":"Sat, 07 Nov 2026","rates":{"INR":83.1,"BAD":-1,"TXT":"x","ZERO":0}}"#,
        ))
        .expect("book");
        assert_eq!(book.rates.len(), 1);
        assert_eq!(book.as_of, "Sat, 07 Nov 2026");
        assert!(parse(upstream(r#"{"result":"error"}"#)).is_none());
        assert!(parse(upstream(r#"{"result":"success","rates":{"X":0}}"#)).is_none());
    }
}
