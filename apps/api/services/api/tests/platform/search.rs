//! Search end to end: scoped to the session's institution, bounded, and limited to what the role
//! may already list.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::too_many_lines
)]

#[path = "../kits/academic/mod.rs"]
mod academics;
#[path = "../support/mod.rs"]
mod support;

use academics::{A, B, class, learner};
use http::StatusCode;
use persistence::testing::TempPostgres;
use support::World;

#[tokio::test]
async fn search_is_scoped_bounded_and_permissioned() {
    let server = TempPostgres::start().await.unwrap();
    let w = World::new(&server).await;
    let (founder_a, _) = w.person("founder-a").await;
    let (founder_b, owner_b) = w.person("founder-b").await;
    w.workspace(A, &founder_a).await;
    w.workspace(B, &founder_b).await;
    w.member(B, &founder_b, "owner").await;
    let (_, owner_a) = w.staff_member(A, "owner-a", "owner").await;
    let class_a = class(&w, A, 1, "Class Maple", 0).await;
    learner(&w, A, 1, "Asha", &class_a, None).await;
    learner(&w, A, 2, "Bala", &class_a, None).await;
    let class_b = class(&w, B, 2, "Class Maple B", 0).await;
    learner(&w, B, 3, "Ashwin", &class_b, None).await;

    let found = w.get("/v1/search?q=asha", &owner_a).await;
    assert_eq!(found.status, StatusCode::OK, "{}", found.body);
    let hits = found.body["hits"].as_array().unwrap();
    assert_eq!(hits.len(), 1, "{hits:?}");
    assert_eq!(hits[0]["kind"], "student");

    // Matches anywhere in a name, across kinds, and only in the caller's institution.
    let maple = w.get("/v1/search?q=maple", &owner_a).await;
    assert_eq!(maple.body["hits"][0]["kind"], "class");
    assert_eq!(maple.body["hits"].as_array().unwrap().len(), 1);
    let theirs = w.get("/v1/search?q=ashwin", &owner_a).await;
    assert_eq!(theirs.body["hits"].as_array().unwrap().len(), 0);
    let b_sees = w.get("/v1/search?q=ashwin", &owner_b).await;
    assert_eq!(b_sees.body["hits"].as_array().unwrap().len(), 1);

    // Limits and shape.
    let one = w.get("/v1/search?q=a&limit=1", &owner_a).await;
    assert_eq!(one.status, StatusCode::BAD_REQUEST);
    let capped = w
        .get("/v1/search?q=an&limit=1000&kinds=student", &owner_a)
        .await;
    assert!(capped.body["hits"].as_array().unwrap().len() <= 50);
    assert_eq!(
        w.get("/v1/search?q=asha&kinds=medical", &owner_a)
            .await
            .status,
        StatusCode::BAD_REQUEST
    );
    assert_eq!(
        w.get("/v1/search?q=asha", "garbage").await.status,
        StatusCode::UNAUTHORIZED
    );
    // A wildcard typed by the person is text, not a pattern.
    assert_eq!(
        w.get("/v1/search?q=%25%25", &owner_a).await.body["hits"]
            .as_array()
            .unwrap()
            .len(),
        0
    );
}
