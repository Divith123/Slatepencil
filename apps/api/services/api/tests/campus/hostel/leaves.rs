//! "leaves" of the legacy spec.

use http::StatusCode;
use serde_json::{Value, json};

use super::{Fx, said};

/// A resident in a bed: `(student, bed)`.
async fn resident(f: &Fx, name: &str) -> String {
    let h = f.hostel(2, &format!("B{name}")).await;
    let id = f.student(name).await;
    f.housed(&id, &h.beds[0]).await;
    id
}

async fn decide(f: &Fx, leave: &str, body: Value) -> super::Reply {
    f.world
        .post(
            &format!("/v1/hostel/leaves/{leave}/decision"),
            &f.admin,
            &body,
        )
        .await
}

async fn cancel(f: &Fx, leave: &str) -> super::Reply {
    f.world
        .post(
            &format!("/v1/hostel/leaves/{leave}/cancel"),
            &f.admin,
            &json!({}),
        )
        .await
}

pub(crate) async fn asking_and_deciding(f: &Fx) {
    let w = &f.world;
    // "asks for a leave that starts today or later and ends after it starts"
    let chetan = resident(f, "Chetan").await;
    let past = f.ask_leave(&chetan, -1, 2).await;
    assert_eq!(
        (past.status, said(&past)),
        (StatusCode::BAD_REQUEST, "A leave cannot start in the past.")
    );
    let same = f.ask_leave(&chetan, 0, 0).await;
    assert_eq!(
        (same.status, said(&same)),
        (
            StatusCode::BAD_REQUEST,
            "They must be back after the day they leave."
        )
    );
    let long = f.ask_leave(&chetan, 1, 100).await;
    assert_eq!(
        (long.status, said(&long)),
        (StatusCode::BAD_REQUEST, "A leave can be at most 90 nights.")
    );
    let odd = w
        .post(
            "/v1/hostel/leaves",
            &f.admin,
            &json!({"studentId": chetan, "leavesOn": "2026-02-30", "returnsOn": "2026-03-04"}),
        )
        .await;
    assert_eq!(
        (odd.status, said(&odd)),
        (StatusCode::BAD_REQUEST, "Choose the day they leave.")
    );
    let both = w
        .post(
            "/v1/hostel/leaves",
            &f.admin,
            &json!({"studentId": chetan, "leavesOn": "2026-02-30", "returnsOn": "2026-02-31"}),
        )
        .await;
    assert_eq!(
        said(&both),
        "Choose the day they leave. Choose the day they are back."
    );
    let made = w
        .post(
            "/v1/hostel/leaves",
            &f.admin,
            &json!({"studentId": chetan, "leavesOn": f.day(1).await, "returnsOn": f.day(4).await,
                    "reason": "A wedding in the family", "collectedBy": "His uncle"}),
        )
        .await;
    assert_eq!(made.status, StatusCode::CREATED, "{}", made.body);
    for (key, value) in [
        ("status", json!("requested")),
        ("nights", json!(3)),
        ("reason", json!("A wedding in the family")),
        ("collectedBy", json!("His uncle")),
        ("studentName", json!("Chetan")),
        ("studentId", json!(chetan)),
        ("decidedAt", Value::Null),
        ("decisionNote", json!("")),
        ("leavesOn", json!(f.day(1).await)),
        ("returnsOn", json!(f.day(4).await)),
    ] {
        assert_eq!(made.body[key], value, "{key}");
    }
    assert!(made.body["createdAt"].as_str().unwrap().ends_with('Z'));
    for (body, sentence) in [
        (
            json!({"leavesOn": "2026-11-06", "returnsOn": "2026-11-07"}),
            "Choose a resident.",
        ),
        (
            json!({"studentId": chetan, "returnsOn": "2026-11-07"}),
            "Choose the day they leave.",
        ),
        (
            json!({"studentId": chetan, "leavesOn": "2026-11-06"}),
            "Choose the day they are back.",
        ),
        (
            json!({"studentId": chetan, "leavesOn": "2026-11-06", "returnsOn": "2026-11-07", "reason": "x".repeat(301)}),
            "Keep the reason under 300 characters.",
        ),
        (
            json!({"studentId": chetan, "leavesOn": "2026-11-06", "returnsOn": "2026-11-07", "collectedBy": "x".repeat(121)}),
            "Keep this under 120 characters.",
        ),
    ] {
        let reply = w.post("/v1/hostel/leaves", &f.admin, &body).await;
        assert_eq!(
            (reply.status, said(&reply)),
            (StatusCode::BAD_REQUEST, sentence),
            "{body}"
        );
    }

    // "only takes a leave for someone who sleeps in the hostel"
    let outsider = f.student("Dev").await;
    let reply = f.ask_leave(&outsider, 1, 2).await;
    assert_eq!(
        (reply.status, said(&reply)),
        (
            StatusCode::NOT_FOUND,
            "That person is not living in the hostel."
        )
    );

    // "is decided once, by someone who is recorded, and can be called off after"
    let leave = made.body["id"].as_str().unwrap();
    let approved = decide(f, leave, json!({"decision": "approve", "note": "Agreed"})).await;
    assert_eq!(approved.status, StatusCode::OK, "{}", approved.body);
    assert_eq!(approved.body["status"], "approved");
    assert_eq!(approved.body["decisionNote"], "Agreed");
    assert!(approved.body["decidedAt"].is_string());
    let again = decide(f, leave, json!({"decision": "reject"})).await;
    assert_eq!(
        (again.status, said(&again)),
        (
            StatusCode::CONFLICT,
            "That leave has already been decided or called off."
        )
    );
    let (requested_by, decided_by): (String, Option<String>) =
        sqlx::query_as("select requested_by, decided_by from hostel_leave where id = $1")
            .bind(leave)
            .fetch_one(&f.world.owner)
            .await
            .unwrap();
    assert!(
        requested_by.starts_with("m-w-aaaaaaaa-"),
        "the member who asked is kept"
    );
    assert_eq!(decided_by.as_deref(), Some(requested_by.as_str()));
    let off = cancel(f, leave).await;
    assert_eq!(off.body["status"], "cancelled");
    let (decided_by, cancelled_by): (Option<String>, Option<String>) =
        sqlx::query_as("select decided_by, cancelled_by from hostel_leave where id = $1")
            .bind(leave)
            .fetch_one(&f.world.owner)
            .await
            .unwrap();
    assert!(
        decided_by.is_some() && cancelled_by.is_some(),
        "who approved it is not overwritten"
    );
    let more = cancel(f, leave).await;
    assert_eq!(
        (more.status, said(&more)),
        (
            StatusCode::CONFLICT,
            "That leave cannot be called off any more."
        )
    );

    // "can be turned down, and a turned-down leave cannot be called off or approved later"
    let other = f.ask_leave(&chetan, 1, 2).await;
    let id = other.body["id"].as_str().unwrap();
    let turned = decide(f, id, json!({"decision": "reject", "note": "Exams"})).await;
    assert_eq!(turned.body["status"], "rejected");
    assert_eq!(turned.body["decisionNote"], "Exams");
    let approve = decide(f, id, json!({"decision": "approve"})).await;
    assert_eq!(approve.status, StatusCode::CONFLICT);
    let off = cancel(f, id).await;
    assert_eq!(
        (off.status, said(&off)),
        (
            StatusCode::CONFLICT,
            "That leave cannot be called off any more."
        )
    );
    // The sentences of the pipe, and a leave that is not there.
    for body in [json!({}), json!({"decision": "maybe"})] {
        let reply = decide(f, id, body.clone()).await;
        assert_eq!(
            (reply.status, said(&reply)),
            (StatusCode::BAD_REQUEST, "Approve it or turn it down."),
            "{body}"
        );
    }
    let note = decide(
        f,
        id,
        json!({"decision": "approve", "note": "x".repeat(301)}),
    )
    .await;
    assert_eq!(said(&note), "Keep the note under 300 characters.");
    let ghost = decide(
        f,
        "3f2c1a9e-0000-4000-8000-000000000001",
        json!({"decision": "approve"}),
    )
    .await;
    assert_eq!(
        (ghost.status, said(&ghost)),
        (StatusCode::NOT_FOUND, "That leave is not in the hostel.")
    );
    let ghost = cancel(f, "3f2c1a9e-0000-4000-8000-000000000001").await;
    assert_eq!(
        (ghost.status, said(&ghost)),
        (StatusCode::NOT_FOUND, "That leave is not in the hostel.")
    );
    // A leave whose days have passed cannot be decided or called off.
    let old = f.ask_leave(&chetan, 1, 3).await;
    let old_id = old.body["id"].as_str().unwrap();
    sqlx::query("update hostel_leave set leaves_on = (now() at time zone 'utc')::date - 5, returns_on = (now() at time zone 'utc')::date where id = $1")
        .bind(old_id)
        .execute(&f.world.owner)
        .await
        .unwrap();
    let late = decide(f, old_id, json!({"decision": "approve"})).await;
    assert_eq!(
        (late.status, said(&late)),
        (
            StatusCode::CONFLICT,
            "The days of that leave have already passed."
        )
    );
    let late = cancel(f, old_id).await;
    assert_eq!(
        (late.status, said(&late)),
        (StatusCode::CONFLICT, "That leave is already over.")
    );
}

pub(crate) async fn listing_and_overlaps(f: &Fx) {
    let w = &f.world;
    // "refuses a leave that overlaps one already asked for"
    let studentid = resident(f, "Dara").await;
    let first = f.ask_leave(&studentid, 2, 6).await;
    assert_eq!(first.status, StatusCode::CREATED, "{}", first.body);
    let overlap = f.ask_leave(&studentid, 4, 8).await;
    assert_eq!(overlap.status, StatusCode::CONFLICT);
    assert_eq!(
        said(&overlap),
        "They already have a leave that covers some of these nights."
    );
    let inside = f.ask_leave(&studentid, 3, 5).await;
    assert_eq!(inside.status, StatusCode::CONFLICT);
    let around = f.ask_leave(&studentid, 1, 9).await;
    assert_eq!(around.status, StatusCode::CONFLICT);
    // They are back on the day it ends: the next leave may leave that night.
    let next = f.ask_leave(&studentid, 6, 8).await;
    assert_eq!(next.status, StatusCode::CREATED, "{}", next.body);
    let before = f.ask_leave(&studentid, 0, 2).await;
    assert_eq!(before.status, StatusCode::CREATED, "{}", before.body);
    // A leave called off no longer holds the nights.
    cancel(f, first.body["id"].as_str().unwrap()).await;
    let again = f.ask_leave(&studentid, 3, 5).await;
    assert_eq!(again.status, StatusCode::CREATED, "{}", again.body);

    // "lists what waits for a decision first, and can be filtered"
    let other = resident(f, "Esha").await;
    let a = f.ask_leave(&other, 1, 2).await;
    decide(
        f,
        a.body["id"].as_str().unwrap(),
        json!({"decision": "approve"}),
    )
    .await;
    let b = f.ask_leave(&other, 10, 12).await;
    let all = w
        .get(&format!("/v1/hostel/leaves?studentId={other}"), &f.admin)
        .await;
    let ids: Vec<&Value> = all.body["leaves"]
        .as_array()
        .unwrap()
        .iter()
        .map(|l| &l["id"])
        .collect();
    assert_eq!(ids, [&b.body["id"], &a.body["id"]]);
    assert_eq!(all.body["total"], 2);
    let approved = w
        .get(
            &format!("/v1/hostel/leaves?studentId={other}&status=approved"),
            &f.admin,
        )
        .await;
    assert_eq!(approved.body["leaves"][0]["id"], a.body["id"]);
    assert_eq!(approved.body["total"], 1);
    // Everyone's leaves: waiting first, then approved, then the rest, each latest day first.
    let everyone = w.get("/v1/hostel/leaves", &f.admin).await;
    let order: Vec<(String, String)> = everyone.body["leaves"]
        .as_array()
        .unwrap()
        .iter()
        .map(|l| {
            (
                l["status"].as_str().unwrap().to_owned(),
                l["leavesOn"].as_str().unwrap().to_owned(),
            )
        })
        .collect();
    let rank = |s: &str| match s {
        "requested" => 0,
        "approved" => 1,
        _ => 2,
    };
    assert!(
        order.windows(2).all(|p| rank(&p[0].0) <= rank(&p[1].0)),
        "{order:?}"
    );
    for rank_group in [0, 1, 2] {
        let days: Vec<&String> = order
            .iter()
            .filter(|(s, _)| rank(s) == rank_group)
            .map(|(_, d)| d)
            .collect();
        assert!(
            days.windows(2).all(|p| p[0] >= p[1]),
            "latest first within a group: {days:?}"
        );
    }
    let page = w.get("/v1/hostel/leaves?limit=2&offset=1", &f.admin).await;
    assert_eq!(page.body["leaves"].as_array().unwrap().len(), 2);
    assert_eq!(page.body["total"], everyone.body["total"]);
    for query in ["status=gone", "studentId=nope", "limit=0"] {
        assert_eq!(
            w.get(&format!("/v1/hostel/leaves?{query}"), &f.admin)
                .await
                .status,
            StatusCode::BAD_REQUEST,
            "{query}"
        );
    }
}
