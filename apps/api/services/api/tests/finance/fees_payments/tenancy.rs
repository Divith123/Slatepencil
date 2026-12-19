//! Cases of the fee receipt slice: tenancy.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::too_many_lines
)]

use http::StatusCode;
use serde_json::json;

use super::{B, Fixture, pay};

pub(crate) async fn another_institution_sees_nothing(f: &Fixture) {
    let w = &f.world;
    let made = w
        .post("/v1/fees/payments", &f.accountant, &pay(&f.student, 1000))
        .await;
    let id = made.body["receipt"]["id"].as_str().unwrap().to_owned();

    // B's owner holds fees.edit and fees.view, but only in B.
    let read = w.get(&format!("/v1/fees/payments/{id}"), &f.owner_b).await;
    assert_eq!(
        (read.status, read.body["detail"].as_str().unwrap()),
        (StatusCode::NOT_FOUND, "That receipt was not found.")
    );
    let steal = w
        .post("/v1/fees/payments", &f.owner_b, &pay(&f.student, 1000))
        .await;
    assert_eq!(
        (steal.status, steal.body["detail"].as_str().unwrap()),
        (StatusCode::NOT_FOUND, "That {person} was not found."),
        "A's student does not exist in B"
    );
    // A guessed charge id from A cannot be named by B's own student.
    let (_, _unused) = w.person("unused").await;
    let b_student = w.student(B, 2).await;
    w.charge(B, &b_student, 3, "B fee", 500, "2026-03-01").await;
    let mixed = w
        .post(
            "/v1/fees/payments",
            &f.owner_b,
            &json!({"studentId": b_student, "amount": 100, "method": "cash", "chargeIds": [f.jan]}),
        )
        .await;
    assert_eq!(
        (mixed.status, mixed.body["detail"].as_str().unwrap()),
        (
            StatusCode::BAD_REQUEST,
            "One of those charges does not belong to this {person}."
        )
    );
    assert_eq!(
        w.count(&format!(
            "select count(*) from fee_payment where workspace_id = '{B}'"
        ))
        .await,
        0
    );

    // Same ids and numbers in two institutions never collide; each runs its own receipt counter.
    let own = w
        .post("/v1/fees/payments", &f.owner_b, &pay(&b_student, 100))
        .await;
    assert_eq!(
        (own.status, own.body["receipt"]["receiptNumber"].clone()),
        (StatusCode::CREATED, json!(1))
    );

    // The database says the same without any help from the application: as the API's own role,
    // with no workspace bound, nothing is visible at all.
    let unbound: i64 = sqlx::query_scalar("select count(*) from fee_payment")
        .fetch_one(&w.app_pool)
        .await
        .unwrap();
    assert_eq!(unbound, 0);
    let letter_ids: Vec<String> = sqlx::query_scalar("select id from fee_charge")
        .fetch_all(&w.app_pool)
        .await
        .unwrap();
    assert_eq!(letter_ids, Vec::<String>::new());
}

/// Row-level security is a second defence, not the first: with it switched off (the API connected
/// as the table owner), the application's own checks still keep one institution out of another.
pub(crate) async fn the_application_isolates_tenants_on_its_own(f: &Fixture) {
    let bare = f.world.without_rls();
    let made = bare
        .post("/v1/fees/payments", &f.accountant, &pay(&f.student, 1000))
        .await;
    assert_eq!(made.status, StatusCode::CREATED);
    let id = made.body["receipt"]["id"].as_str().unwrap().to_owned();
    assert_eq!(
        bare.get(&format!("/v1/fees/payments/{id}"), &f.owner_b)
            .await
            .status,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        bare.post("/v1/fees/payments", &f.owner_b, &pay(&f.student, 1000))
            .await
            .status,
        StatusCode::NOT_FOUND
    );
    let b_student = bare.student(B, 2).await;
    let mixed = bare
        .post(
            "/v1/fees/payments",
            &f.owner_b,
            &json!({"studentId": b_student, "amount": 100, "method": "cash", "chargeIds": [f.jan]}),
        )
        .await;
    assert_eq!(mixed.status, StatusCode::BAD_REQUEST);
    // Without RLS the database itself would show everything, which is exactly what this case removes.
    let visible: i64 = sqlx::query_scalar("select count(*) from fee_payment")
        .fetch_one(&bare.app_pool)
        .await
        .unwrap();
    assert_eq!(visible, 1);
    assert_eq!(
        bare.count(&format!(
            "select count(*) from fee_payment where workspace_id = '{B}'"
        ))
        .await,
        0
    );
}

pub(crate) async fn the_contract_is_published_and_private_by_default(f: &Fixture) {
    let doc = f
        .world
        .call("GET", "/v1/openapi.json", None, &[], None)
        .await;
    assert_eq!(doc.status, StatusCode::OK);
    let paths = doc.body["paths"].as_object().unwrap();
    let mut open = Vec::new();
    for (path, item) in paths {
        for (method, operation) in item.as_object().unwrap() {
            if operation.get("security").is_none() {
                open.push(format!("{} {path}", method.to_uppercase()));
            }
        }
    }
    open.sort();
    // The platform has other public routes of its own now (OneRoster, invitations, certificate checks,
    // sign-in metadata); each is judged by its module. The fee desk and the books are all private.
    assert!(
        open.iter().any(|route| route == "GET /health")
            && open.iter().any(|route| route == "GET /ready"),
        "{open:?}"
    );
    let private_by_default: Vec<&String> = open
        .iter()
        .filter(|route| route.contains("/v1/fees") || route.contains("/v1/ledger"))
        .collect();
    assert!(
        private_by_default.is_empty(),
        "every fee and ledger route declares that it needs a session: {private_by_default:?}"
    );
    assert!(
        paths.contains_key("/v1/fees/payments") && paths.contains_key("/v1/fees/payments/{id}")
    );
    assert_eq!(
        doc.body["components"]["securitySchemes"]["session"]["name"],
        "better-auth.session_token"
    );
    assert!(doc.body["components"]["schemas"]["Problem"].is_object());
}
