//! Who may do what, and the templates and zones cards are made from.

use http::StatusCode;
use serde_json::json;

use super::{Fx, Put};

const ID: &str = "3f2c1a9e-0000-4000-8000-000000000001";

pub(crate) async fn who_may_do_what(f: &Fx) {
    let w = &f.world;
    for path in [
        "/v1/cards",
        "/v1/cards/templates",
        "/v1/cards/zones",
        "/v1/cards/log",
        "/v1/cards/holders?q=as",
    ] {
        assert_eq!(w.get(path, &f.admin).await.status, StatusCode::OK, "{path}");
        for cookie in [&f.gate, &f.teacher, &f.guardian] {
            assert_eq!(
                w.get(path, cookie).await.status,
                StatusCode::FORBIDDEN,
                "{path}"
            );
        }
        assert_eq!(
            w.get(path, "garbage").await.status,
            StatusCode::UNAUTHORIZED
        );
    }
    // The gate scans; the admin may too, nobody else.
    for path in ["/v1/scans", "/v1/scans/today", "/v1/scans/zones"] {
        assert_eq!(w.get(path, &f.gate).await.status, StatusCode::OK, "{path}");
        assert_eq!(w.get(path, &f.admin).await.status, StatusCode::OK, "{path}");
        assert_eq!(
            w.get(path, &f.teacher).await.status,
            StatusCode::FORBIDDEN,
            "{path}"
        );
    }
    let verify = json!({"code": "SP1.x", "zoneId": ID});
    assert_eq!(
        w.post("/v1/scans/verify", &f.teacher, &verify).await.status,
        StatusCode::FORBIDDEN
    );
    assert_eq!(
        w.post("/v1/scans/verify", &f.gate, &verify).await.status,
        StatusCode::NOT_FOUND,
        "no such door"
    );
    // Making and changing cards is for those who may edit them: the gate only reads nothing here.
    let template = json!({"name": "T", "holder": "student", "validMonths": 12, "accent": "sky"});
    assert_eq!(
        w.post("/v1/cards/templates", &f.gate, &template)
            .await
            .status,
        StatusCode::FORBIDDEN
    );
    assert_eq!(
        w.post("/v1/cards", &f.gate, &json!({})).await.status,
        StatusCode::FORBIDDEN
    );
    assert_eq!(
        w.post("/v1/cards/print", &f.gate, &json!({"ids": []}))
            .await
            .status,
        StatusCode::FORBIDDEN
    );
    assert_eq!(
        w.post(
            &format!("/v1/cards/{ID}/withdraw"),
            &f.gate,
            &json!({"reason": "lost"})
        )
        .await
        .status,
        StatusCode::FORBIDDEN
    );
    assert_eq!(
        w.put(
            &format!("/v1/cards/{ID}/access"),
            &f.gate,
            &json!({"zones": []})
        )
        .await
        .status,
        StatusCode::FORBIDDEN
    );
    // An address that is no id is no card.
    assert_eq!(
        w.get("/v1/cards/nope", &f.admin).await.status,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        w.post(
            "/v1/cards/nope/replace",
            &f.admin,
            &json!({"reason": "lost"})
        )
        .await
        .status,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        w.get(&format!("/v1/cards/{ID}"), &f.admin).await.status,
        StatusCode::NOT_FOUND
    );
}

pub(crate) async fn templates_and_zones(f: &Fx) {
    let w = &f.world;
    let template = f.template("Student card", "student", 12).await;
    let listed = w.get("/v1/cards/templates", &f.admin).await;
    assert_eq!(
        listed.body["templates"][0],
        json!({"id": template, "name": "Student card", "holder": "student", "validMonths": 12, "footer": "Return if found", "accent": "sky", "retired": false})
    );
    let saved = w
        .put(&format!("/v1/cards/templates/{template}"), &f.admin, &json!({"name": "Pupil card", "holder": "student", "validMonths": 6, "accent": "green"}))
        .await;
    assert_eq!(
        (
            saved.status,
            saved.body["footer"].clone(),
            saved.body["validMonths"].clone()
        ),
        (StatusCode::OK, json!(""), json!(6))
    );
    assert_eq!(
        w.post(
            &format!("/v1/cards/templates/{template}/retire"),
            &f.admin,
            &json!({})
        )
        .await
        .body["retired"],
        json!(true)
    );
    assert_eq!(
        w.get("/v1/cards/templates", &f.admin).await.body["templates"],
        json!([])
    );
    assert_eq!(
        w.get("/v1/cards/templates?retired=true", &f.admin)
            .await
            .body["templates"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
    assert_eq!(
        w.post(
            &format!("/v1/cards/templates/{template}/restore"),
            &f.admin,
            &json!({})
        )
        .await
        .body["retired"],
        json!(false)
    );
    for (body, message) in [
        (json!({}), "Give the template a name."),
        (
            json!({"name": "T"}),
            "Say whether it is for {person.many} or for staff.",
        ),
        (
            json!({"name": "T", "holder": "staff", "validMonths": 61, "accent": "sky"}),
            "A card is good for at most 60 months.",
        ),
        (
            json!({"name": "T", "holder": "staff", "validMonths": 0, "accent": "sky"}),
            "A card is good for at least a month.",
        ),
        (
            json!({"name": "T", "holder": "staff", "validMonths": 3, "accent": "red"}),
            "Choose a colour from the list.",
        ),
    ] {
        let reply = w.post("/v1/cards/templates", &f.admin, &body).await;
        assert_eq!(
            (reply.status, reply.body["detail"].as_str()),
            (StatusCode::BAD_REQUEST, Some(message)),
            "{body}"
        );
    }
    assert_eq!(
        w.put(
            &format!("/v1/cards/templates/{ID}"),
            &f.admin,
            &json!({"name": "T", "holder": "staff", "validMonths": 3, "accent": "sky"})
        )
        .await
        .status,
        StatusCode::NOT_FOUND
    );

    // Zones: a name is kept to one, whatever its case.
    let gate = f.zone("Main gate", "students", true).await;
    let dup = w
        .post(
            "/v1/cards/zones",
            &f.admin,
            &json!({"name": "  main GATE ", "defaultFor": "none", "open": true}),
        )
        .await;
    assert_eq!(
        (dup.status, dup.body["detail"].as_str()),
        (
            StatusCode::CONFLICT,
            Some("A zone with that name exists already.")
        )
    );
    let lab = f.zone("Lab", "none", true).await;
    let clash = w
        .put(
            &format!("/v1/cards/zones/{lab}"),
            &f.admin,
            &json!({"name": "MAIN gate", "defaultFor": "none", "open": true}),
        )
        .await;
    assert_eq!(clash.status, StatusCode::CONFLICT);
    let closed = w
        .put(
            &format!("/v1/cards/zones/{gate}"),
            &f.admin,
            &json!({"name": "Main gate", "defaultFor": "students", "open": false}),
        )
        .await;
    assert_eq!(closed.body["open"], json!(false));
    assert_eq!(
        w.post(
            &format!("/v1/cards/zones/{lab}/retire"),
            &f.admin,
            &json!({})
        )
        .await
        .body["retired"],
        json!(true)
    );
    assert_eq!(
        w.get("/v1/cards/zones", &f.admin).await.body["zones"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
    assert_eq!(
        w.get("/v1/cards/zones?retired=true", &f.admin).await.body["zones"]
            .as_array()
            .unwrap()
            .len(),
        2
    );
    assert_eq!(
        w.post(
            &format!("/v1/cards/zones/{lab}/restore"),
            &f.admin,
            &json!({})
        )
        .await
        .body["retired"],
        json!(false)
    );
    for (body, message) in [
        (json!({}), "Give the zone a name."),
        (json!({"name": "Z"}), "Say whose cards are given this zone."),
        (
            json!({"name": "Z", "defaultFor": "none"}),
            "Say whether the zone is open to cards.",
        ),
    ] {
        let reply = w.post("/v1/cards/zones", &f.admin, &body).await;
        assert_eq!(
            (reply.status, reply.body["detail"].as_str()),
            (StatusCode::BAD_REQUEST, Some(message)),
            "{body}"
        );
    }
    // Every change is logged; the log is read newest first, by kind and in pages.
    let log = w.get("/v1/cards/log", &f.admin).await;
    assert_eq!(
        log.body["events"][0]["summary"],
        "The zone Lab is used again."
    );
    let kinds = w.get("/v1/cards/log?kind=zone.saved", &f.admin).await;
    let summaries: Vec<&str> = kinds.body["events"]
        .as_array()
        .unwrap()
        .iter()
        .map(|e| e["summary"].as_str().unwrap())
        .collect();
    assert_eq!(
        summaries,
        [
            "The zone Main gate was changed and is closed to cards.",
            "The zone Lab was added.",
            "The zone Main gate was added."
        ]
    );
    assert_eq!(
        w.get("/v1/cards/log?limit=2&offset=1", &f.admin).await.body["events"]
            .as_array()
            .unwrap()
            .len(),
        2
    );
    assert_eq!(
        w.get("/v1/cards/log?kind=nope", &f.admin).await.status,
        StatusCode::BAD_REQUEST
    );
    // Each institution has its own.
    assert_eq!(
        w.get("/v1/cards/zones?retired=true", &f.owner_b).await.body["zones"],
        json!([])
    );
    assert_eq!(
        w.post(
            &format!("/v1/cards/zones/{gate}/retire"),
            &f.owner_b,
            &json!({})
        )
        .await
        .status,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        w.post(
            &format!("/v1/cards/templates/{template}/retire"),
            &f.owner_b,
            &json!({})
        )
        .await
        .status,
        StatusCode::NOT_FOUND
    );
    let same_name = w
        .post(
            "/v1/cards/zones",
            &f.owner_b,
            &json!({"name": "Main gate", "defaultFor": "none", "open": true}),
        )
        .await;
    assert_eq!(
        same_name.status,
        StatusCode::CREATED,
        "the name is kept to one within an institution"
    );
}
