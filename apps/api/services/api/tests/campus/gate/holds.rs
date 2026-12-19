//! "a supervisor deciding a hold" of the legacy spec.

use http::StatusCode;
use serde_json::{Value, json};

use super::{Fx, said};

/// A child with a release to a stranger waiting for a decision: `(child, hold)`.
async fn held(f: &Fx, first: &str) -> (String, String) {
    let child = f.child(first, "Nair", None).await;
    let result = f
        .handover(json!({"studentId": child, "name": "Stranger Danger", "idChecked": true}))
        .await;
    assert_eq!(result["outcome"], "held");
    (child, result["releaseId"].as_str().unwrap().to_owned())
}

async fn resolve(f: &Fx, cookie: &str, hold: &str, resolution: &str, note: &str) -> super::Reply {
    f.world
        .post(
            &format!("/v1/gate/releases/{hold}/resolve"),
            cookie,
            &json!({"resolution": resolution, "note": note}),
        )
        .await
}

pub(crate) async fn a_supervisor_decides(f: &Fx) {
    // "hands the child over, with who decided and why on the record"
    let (_, hold) = held(f, "Rishi").await;
    let done = resolve(
        f,
        &f.admin2,
        &hold,
        "released",
        "Mother phoned and confirmed",
    )
    .await;
    assert_eq!(done.status, StatusCode::OK, "{}", done.body);
    for (key, value) in [
        ("outcome", json!("released")),
        ("resolvedByName", json!("Person admin2")),
        ("resolutionNote", json!("Mother phoned and confirmed")),
        ("reason", json!("not_authorised")),
        ("releasedTo", json!("Stranger Danger")),
    ] {
        assert_eq!(done.body[key], value, "{key}");
    }
    assert!(done.body["resolvedAt"].is_string());
    let found = f.lookup("rishi").await;
    assert_eq!(found[0]["holdOpen"], false);
    assert_eq!(found[0]["out"]["to"], "Stranger Danger");
    let log = f.log("kind=release.resolved").await;
    assert_eq!(
        log["events"][0]["summary"],
        "Rishi Nair: the hold was lifted and they were handed to Stranger Danger. Reason: Mother phoned and confirmed"
    );
    assert_eq!(log["events"][0]["actorName"], "Person admin2");
    // The child is out now: the board counts them, and the hold is no longer waiting.
    assert_eq!(
        f.world.get("/v1/gate/today", &f.officer).await.body["childrenOut"],
        1
    );
    assert_eq!(
        f.world.get("/v1/gate/today", &f.officer).await.body["openHolds"],
        0
    );

    // "refuses, and the child is not handed over"
    let (_, hold) = held(f, "Sita").await;
    let refused = resolve(f, &f.admin, &hold, "refused", "Could not be confirmed").await;
    assert_eq!(refused.body["outcome"], "refused");
    let found = f.lookup("sita").await;
    assert_eq!(
        (found[0]["holdOpen"].clone(), found[0]["out"].clone()),
        (json!(false), Value::Null)
    );
    assert_eq!(f.releases("open").await, Vec::<Value>::new());
    let log = f.log("kind=release.resolved").await;
    assert_eq!(
        log["events"][0]["summary"],
        "Sita Nair: the hold was upheld and they were not handed to Stranger Danger. Reason: Could not be confirmed"
    );
    // A decision once made stands.
    let again = resolve(f, &f.admin, &hold, "released", "Changed my mind").await;
    assert_eq!(
        (again.status, said(&again)),
        (StatusCode::CONFLICT, "That hold has already been decided.")
    );

    // "only hands a child over on the day of the hold, but closes an old hold either way"
    let (_, old) = held(f, "Tarun").await;
    sqlx::query("update gate_release set day = '2020-01-01' where id = $1")
        .bind(&old)
        .execute(&f.world.owner)
        .await
        .unwrap();
    let late = resolve(f, &f.admin, &old, "released", "late").await;
    assert_eq!(late.status, StatusCode::CONFLICT);
    assert_eq!(
        said(&late),
        "That hold is from 1 January 2020. A {person} can only be handed over on the day of the hold; refuse it to close it."
    );
    let closed = resolve(f, &f.admin, &old, "refused", "Stale").await;
    assert_eq!(closed.body["outcome"], "refused");

    // The sentences of the pipe.
    for (body, sentence) in [
        (json!({"note": "x"}), "Release them or refuse."),
        (
            json!({"resolution": "maybe", "note": "x"}),
            "Release them or refuse.",
        ),
        (
            json!({"resolution": "released"}),
            "Say why, so the record shows the reason.",
        ),
        (
            json!({"resolution": "released", "note": "x".repeat(301)}),
            "Keep the note under 300 characters.",
        ),
    ] {
        let (_, hold) = held(f, "Uma").await;
        let reply = f
            .world
            .post(
                &format!("/v1/gate/releases/{hold}/resolve"),
                &f.admin,
                &body,
            )
            .await;
        assert_eq!(
            (reply.status, said(&reply)),
            (StatusCode::BAD_REQUEST, sentence),
            "{body}"
        );
        // A hold that was not decided is still waiting.
        let state: String = sqlx::query_scalar("select outcome from gate_release where id = $1")
            .bind(&hold)
            .fetch_one(&f.world.owner)
            .await
            .unwrap();
        assert_eq!(state, "held");
        sqlx::query("delete from gate_release where id = $1")
            .bind(&hold)
            .execute(&f.world.owner)
            .await
            .unwrap();
    }
}

pub(crate) async fn what_a_supervisor_cannot_do(f: &Fx) {
    // "cannot hand a child to someone who is barred, whatever the supervisor writes"
    let child = f.child("Sanjay", "Nair", None).await;
    let mother = f.guardian_of(&child, "Meena Nair", "mother").await;
    let allow = f
        .permit(json!({"studentId": child, "effect": "allow", "guardianId": mother}))
        .await;
    let waiting = f
        .handover(json!({"studentId": child, "grantId": allow["id"], "idChecked": false}))
        .await;
    let hold = waiting["releaseId"].as_str().unwrap();
    f.bar(&child, &mother, "Order of 3 Nov").await;
    let blocked = resolve(f, &f.admin2, hold, "released", "I know her").await;
    assert_eq!(blocked.status, StatusCode::CONFLICT);
    assert_eq!(
        said(&blocked),
        "Meena Nair is barred from collecting them. A hold cannot override a bar: withdraw the bar first, with a reason, if it is wrong."
    );
    let state: String = sqlx::query_scalar("select outcome from gate_release where id = $1")
        .bind(hold)
        .fetch_one(&f.world.owner)
        .await
        .unwrap();
    assert_eq!(state, "held", "the refusal changed nothing");
    let refused = resolve(f, &f.admin2, hold, "refused", "Barred").await;
    assert_eq!(refused.body["outcome"], "refused");

    // "does not offer a turned-away attempt to a supervisor to decide"
    let (child, mother, grant) = f.authorised("Vikram").await;
    f.bar(&child, &mother, "Court order").await;
    let turned_away = f
        .handover(json!({"studentId": child, "grantId": grant["id"], "idChecked": true}))
        .await;
    assert_eq!(turned_away["outcome"], "refused");
    let override_ = resolve(
        f,
        &f.admin2,
        turned_away["releaseId"].as_str().unwrap(),
        "released",
        "Override",
    )
    .await;
    assert_eq!(
        (override_.status, said(&override_)),
        (StatusCode::CONFLICT, "That hold has already been decided.")
    );

    // "cannot hand over a child who is already out, or who has left"
    let out = f.child("Tanvi", "Nair", None).await;
    let grant = f
        .permit(json!({"studentId": out, "effect": "allow", "personName": "Parent P"}))
        .await;
    let first = f
        .handover(json!({"studentId": out, "grantId": grant["id"], "idChecked": true}))
        .await;
    assert_eq!(first["outcome"], "released");
    let second = f
        .handover(json!({"studentId": out, "name": "Other Person", "idChecked": true}))
        .await;
    assert_eq!(second["reason"], "already_out");
    let now = resolve(
        f,
        &f.admin2,
        second["releaseId"].as_str().unwrap(),
        "released",
        "ok",
    )
    .await;
    assert_eq!(now.status, StatusCode::CONFLICT);
    assert_eq!(
        said(&now),
        "They have already been released and have not come back."
    );
    let gone = f.child("Usha", "Nair", None).await;
    let pending = f
        .handover(json!({"studentId": gone, "name": "Stranger", "idChecked": true}))
        .await;
    sqlx::query("update student set status = 'former' where id = $1")
        .bind(&gone)
        .execute(&f.world.owner)
        .await
        .unwrap();
    let left = resolve(
        f,
        &f.admin2,
        pending["releaseId"].as_str().unwrap(),
        "released",
        "ok",
    )
    .await;
    assert_eq!(
        (left.status, said(&left)),
        (
            StatusCode::CONFLICT,
            "They are not on the register any more."
        )
    );
    // A hold for a child who has left can still be closed.
    let closed = resolve(
        f,
        &f.admin2,
        pending["releaseId"].as_str().unwrap(),
        "refused",
        "Gone",
    )
    .await;
    assert_eq!(closed.status, StatusCode::OK);

    // A hold that is not there.
    let ghost = resolve(
        f,
        &f.admin,
        "3f2c1a9e-0000-4000-8000-000000000001",
        "refused",
        "x",
    )
    .await;
    assert_eq!(
        (ghost.status, said(&ghost)),
        (
            StatusCode::NOT_FOUND,
            "That release is not in the gate's record."
        )
    );
}
