//! What a card opens, finding people and cards, and printing.

use domain_campus::cards::{is_signed, read_payload};
use http::StatusCode;
use serde_json::json;

use super::{Fx, Put, support::SECRET};

pub(crate) async fn what_a_card_opens(f: &Fx) {
    let w = &f.world;
    let student = f.template("Student card", "student", 12).await;
    let gate = f.zone("Main gate", "none", true).await;
    let lab = f.zone("Lab", "none", true).await;
    let old = f.zone("Old wing", "none", true).await;
    let id = f.card(&f.asha, &student).await;
    let path = format!("/v1/cards/{id}/access");
    // Set in full, each zone with its own days and hours; a zone not listed is taken away.
    let set = w
        .put(&path, &f.admin, &json!({"zones": [
            {"zoneId": lab, "validFrom": "2020-01-01", "validUntil": "2099-12-31", "weekdays": 62, "fromTime": "08:00", "untilTime": "15:30"},
            {"zoneId": gate, "validFrom": "", "fromTime": ""}
        ]}))
        .await;
    assert_eq!(set.status, StatusCode::OK, "{}", set.body);
    assert_eq!(
        set.body["access"],
        json!([
            {"zoneId": lab, "zoneName": "Lab", "validFrom": "2020-01-01", "validUntil": "2099-12-31", "weekdays": 62, "fromTime": "08:00", "untilTime": "15:30"},
            {"zoneId": gate, "zoneName": "Main gate", "validFrom": null, "validUntil": null, "weekdays": null, "fromTime": null, "untilTime": null}
        ]),
        "by zone name"
    );
    let emptied = w
        .put(&path, &f.admin, &json!({"zones": [{"zoneId": gate}]}))
        .await;
    assert_eq!(emptied.body["access"].as_array().unwrap().len(), 1);
    assert_eq!(
        w.put(&path, &f.admin, &json!({"zones": []})).await.body["access"],
        json!([])
    );
    let log = w.get("/v1/cards/log?kind=card.access", &f.admin).await;
    assert_eq!(
        log.body["events"][0]["summary"],
        "The zones card ID-000001 of Asha Student1 opens were changed: 0 now."
    );
    // A window that makes no sense, a zone listed twice, a zone that is not there.
    for (zones, message, status) in [
        (
            json!([{"zoneId": gate, "validFrom": "2026-05-02", "validUntil": "2026-05-01"}]),
            "The last day cannot be before the first day.",
            StatusCode::BAD_REQUEST,
        ),
        (
            json!([{"zoneId": gate, "validFrom": "2026-02-30"}]),
            "Choose a real first day.",
            StatusCode::BAD_REQUEST,
        ),
        (
            json!([{"zoneId": gate, "fromTime": "15:00", "untilTime": "14:00"}]),
            "The end time must be after the start time.",
            StatusCode::BAD_REQUEST,
        ),
        (
            json!([{"zoneId": gate, "fromTime": "9:00"}]),
            "Use a time written as HH:MM.",
            StatusCode::BAD_REQUEST,
        ),
        (
            json!([{"zoneId": gate, "weekdays": 0}]),
            "Choose at least one day of the week.",
            StatusCode::BAD_REQUEST,
        ),
        (
            json!([{"zoneId": gate}, {"zoneId": gate}]),
            "A zone is listed twice.",
            StatusCode::BAD_REQUEST,
        ),
        (
            json!([{"zoneId": "3f2c1a9e-0000-4000-8000-0000000000ee"}]),
            "One of those zones does not exist.",
            StatusCode::NOT_FOUND,
        ),
        (
            json!([[]]),
            "One of those zones does not exist.",
            StatusCode::NOT_FOUND,
        ),
        (
            json!("x"),
            "List the zones the card opens.",
            StatusCode::BAD_REQUEST,
        ),
    ] {
        let reply = w.put(&path, &f.admin, &json!({"zones": zones})).await;
        assert_eq!(
            (reply.status, reply.body["detail"].as_str()),
            (status, Some(message)),
            "{zones}"
        );
    }
    let foreign: String = sqlx::query_scalar("insert into card_zone (id, workspace_id, name) values ('3f2c1a9e-0000-4000-8000-0000000000bb', 'w-bbbbbbbb', 'Foreign') returning id").fetch_one(&f.world.owner).await.unwrap();
    assert_eq!(
        w.put(&path, &f.admin, &json!({"zones": [{"zoneId": foreign}]}))
            .await
            .status,
        StatusCode::NOT_FOUND
    );
    // A retired zone cannot be given, though one the card already has may stay.
    w.put(&path, &f.admin, &json!({"zones": [{"zoneId": old}]}))
        .await;
    w.post(
        &format!("/v1/cards/zones/{old}/retire"),
        &f.admin,
        &json!({}),
    )
    .await;
    let keep = w
        .put(
            &path,
            &f.admin,
            &json!({"zones": [{"zoneId": old, "weekdays": 2}]}),
        )
        .await;
    assert_eq!(keep.status, StatusCode::OK, "{}", keep.body);
    w.post(
        &format!("/v1/cards/zones/{lab}/retire"),
        &f.admin,
        &json!({}),
    )
    .await;
    let give = w
        .put(
            &path,
            &f.admin,
            &json!({"zones": [{"zoneId": old}, {"zoneId": lab}]}),
        )
        .await;
    assert_eq!(
        (give.status, give.body["detail"].as_str()),
        (
            StatusCode::CONFLICT,
            Some("A zone that is no longer used cannot be given.")
        )
    );
    // Never to a withdrawn card; another institution's card is not found.
    assert_eq!(
        w.put(&path, &f.owner_b, &json!({"zones": []})).await.status,
        StatusCode::NOT_FOUND
    );
    w.post(
        &format!("/v1/cards/{id}/withdraw"),
        &f.admin,
        &json!({"reason": "lost"}),
    )
    .await;
    let withdrawn = w.put(&path, &f.admin, &json!({"zones": []})).await;
    assert_eq!(
        (withdrawn.status, withdrawn.body["detail"].as_str()),
        (
            StatusCode::CONFLICT,
            Some("A withdrawn card cannot be given anything.")
        )
    );
}

pub(crate) async fn finding_people_and_cards(f: &Fx) {
    let w = &f.world;
    let student = f.template("Student card", "student", 12).await;
    let staff = f.template("Staff card", "staff", 12).await;
    let asha = f.card(&f.asha, &student).await;
    f.issue("staff", &f.mr_rao, &staff, json!({})).await;
    // A few letters find students and staff, each with the card they hold now.
    let found = w.get("/v1/cards/holders?q=%20Asha", &f.admin).await;
    assert_eq!(found.status, StatusCode::OK);
    let names: Vec<(&str, &str)> = found.body["holders"]
        .as_array()
        .unwrap()
        .iter()
        .map(|h| (h["kind"].as_str().unwrap(), h["name"].as_str().unwrap()))
        .collect();
    assert_eq!(
        names,
        [("student", "Asha Student1"), ("student", "Asha Student2")]
    );
    assert_eq!(
        found.body["holders"][0]["card"],
        json!({"id": asha, "number": 1, "label": "ID-000001"})
    );
    assert_eq!(found.body["holders"][1]["card"], json!(null));
    let staff_found = w.get("/v1/cards/holders?q=meera", &f.admin).await;
    assert_eq!(staff_found.body["holders"][0]["group"], "Math teacher");
    assert_eq!(staff_found.body["holders"][0]["card"]["label"], "ID-000002");
    assert_eq!(staff_found.body["holders"][1]["card"], json!(null));
    assert_eq!(
        w.get("/v1/cards/holders?q=e-2", &f.admin).await.body["holders"][0]["name"],
        "Meera Das"
    );
    assert_eq!(
        w.get("/v1/cards/holders?q=a", &f.admin).await.body["holders"],
        json!([]),
        "one letter is no search"
    );
    assert_eq!(
        w.get("/v1/cards/holders?q=asha", &f.owner_b).await.body["holders"]
            .as_array()
            .unwrap()
            .len(),
        1,
        "only the institution's own"
    );
    // The list: newest first, by state, kind of holder, name, number and card number.
    let all = w.get("/v1/cards", &f.admin).await;
    assert_eq!(all.body["total"], 2);
    assert_eq!(all.body["cards"][0]["label"], "ID-000002");
    assert_eq!(
        w.get("/v1/cards?holder=staff", &f.admin).await.body["total"],
        1
    );
    assert_eq!(
        w.get("/v1/cards?q=rao", &f.admin).await.body["cards"][0]["holderName"],
        "Meera Rao"
    );
    assert_eq!(
        w.get("/v1/cards?q=a-1", &f.admin).await.body["cards"][0]["label"],
        "ID-000001"
    );
    assert_eq!(
        w.get("/v1/cards?q=2", &f.admin).await.body["cards"][0]["label"],
        "ID-000002",
        "a card number"
    );
    assert_eq!(
        w.get("/v1/cards?state=revoked", &f.admin).await.body["total"],
        0
    );
    w.post(
        &format!("/v1/cards/{asha}/withdraw"),
        &f.admin,
        &json!({"reason": "left"}),
    )
    .await;
    assert_eq!(
        w.get("/v1/cards?state=revoked", &f.admin).await.body["total"],
        1
    );
    assert_eq!(
        w.get("/v1/cards?state=active", &f.admin).await.body["total"],
        1
    );
    sqlx::query("update card_credential set valid_from = '2099-01-01', valid_until = '2099-12-31' where number = 2").execute(&f.world.owner).await.unwrap();
    assert_eq!(
        w.get("/v1/cards?state=upcoming", &f.admin).await.body["total"],
        1
    );
    sqlx::query("update card_credential set valid_from = '2000-01-01', valid_until = '2000-12-31' where number = 2").execute(&f.world.owner).await.unwrap();
    assert_eq!(
        w.get("/v1/cards?state=expired", &f.admin).await.body["cards"][0]["state"],
        "expired"
    );
    assert_eq!(
        w.get("/v1/cards?limit=1&offset=1", &f.admin).await.body["cards"][0]["label"],
        "ID-000001"
    );
    assert_eq!(
        w.get("/v1/cards?state=nope", &f.admin).await.status,
        StatusCode::BAD_REQUEST
    );
    assert_eq!(w.get("/v1/cards", &f.owner_b).await.body["total"], 0);
    assert_eq!(
        w.get(&format!("/v1/cards/{asha}"), &f.owner_b).await.status,
        StatusCode::NOT_FOUND
    );
}

pub(crate) async fn printing(f: &Fx) {
    let w = &f.world;
    let student = f.template("Student card", "student", 12).await;
    let a = f.card(&f.asha, &student).await;
    let b = f.card(&f.ben, &student).await;
    let printed = w
        .post("/v1/cards/print", &f.admin, &json!({"ids": [b, a, a]}))
        .await;
    assert_eq!(printed.status, StatusCode::OK, "{}", printed.body);
    let cards = printed.body["cards"].as_array().unwrap();
    assert_eq!(
        cards
            .iter()
            .map(|c| c["label"].as_str().unwrap())
            .collect::<Vec<_>>(),
        ["ID-000001", "ID-000002"],
        "by number"
    );
    let first = &cards[0];
    assert_eq!(
        (
            first["holderName"].clone(),
            first["footer"].clone(),
            first["institution"].clone(),
            first["accent"].clone(),
            first["holderGroup"].clone()
        ),
        (
            json!("Asha Student1"),
            json!("Return if found"),
            json!("Synthetic w-aaaaaaaa"),
            json!("sky"),
            json!("Class 5")
        )
    );
    // The code is the card's own signed QR: signed with the server's key for this institution.
    let payload = read_payload(first["payload"].as_str().unwrap()).unwrap();
    assert_eq!(payload.card_id, a);
    assert!(is_signed(SECRET, super::A, &payload));
    assert!(
        !is_signed(SECRET, super::B, &payload),
        "the same card is nothing in another institution"
    );
    assert!(!is_signed("another secret", super::A, &payload));
    assert!(
        !first.to_string().contains(SECRET),
        "the key never leaves the server"
    );
    let log = w.get("/v1/cards/log?kind=card.printed", &f.admin).await;
    assert_eq!(
        log.body["events"][0]["summary"],
        "Printed ID-000001, ID-000002."
    );
    // Not a withdrawn card, not another institution's, not none, not more than 24.
    w.post(
        &format!("/v1/cards/{b}/withdraw"),
        &f.admin,
        &json!({"reason": "lost"}),
    )
    .await;
    let withdrawn = w
        .post("/v1/cards/print", &f.admin, &json!({"ids": [a, b]}))
        .await;
    assert_eq!(
        (withdrawn.status, withdrawn.body["detail"].as_str()),
        (
            StatusCode::CONFLICT,
            Some("A withdrawn card cannot be printed.")
        )
    );
    assert_eq!(
        w.post("/v1/cards/print", &f.owner_b, &json!({"ids": [a]}))
            .await
            .status,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        w.post(
            "/v1/cards/print",
            &f.admin,
            &json!({"ids": ["3f2c1a9e-0000-4000-8000-0000000000ee"]})
        )
        .await
        .status,
        StatusCode::NOT_FOUND
    );
    let none = w
        .post("/v1/cards/print", &f.admin, &json!({"ids": []}))
        .await;
    assert_eq!(
        (none.status, none.body["detail"].as_str()),
        (StatusCode::BAD_REQUEST, Some("Choose the cards to print."))
    );
    let many: Vec<&str> = vec![a.as_str(); 25];
    assert_eq!(
        w.post("/v1/cards/print", &f.admin, &json!({"ids": many}))
            .await
            .body["detail"],
        "Print at most 24 cards at a time."
    );
    assert_eq!(
        w.post("/v1/cards/print", &f.admin, &json!({"ids": ["x"]}))
            .await
            .body["detail"],
        "Choose cards from the list."
    );
    assert_eq!(
        f.world
            .count("select count(*) from card_event where kind = 'card.printed'")
            .await,
        1,
        "a refused print is not logged"
    );
}
