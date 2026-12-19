//! Another institution: every legacy "keeps one institution's ... out of another's" case, with
//! row-level security on and with the application alone (the table owner is not bound by it).

use http::StatusCode;
use serde_json::{Value, json};

use super::{B, Fx, said};

pub(crate) async fn another_institution(f: &Fx) {
    // What belongs to A: a visitor, a pass, a child with a permission, a hold, a handover.
    let visit = f
        .walk_in("Their visitor", json!({"badgeNo": "T1"}))
        .await
        .body;
    let issued = f.plan(&f.day(0).await, json!({})).await;
    let appointment = issued["appointment"]["id"].as_str().unwrap().to_owned();
    let (child, _, grant) = f.authorised("Rani").await;
    let grant_id = grant["id"].as_str().unwrap().to_owned();
    let stranger = f.child("Omar", "Nair", None).await;
    let hold = f
        .handover(json!({"studentId": stranger, "name": "Stranger", "idChecked": true}))
        .await["releaseId"]
        .as_str()
        .unwrap()
        .to_owned();
    let out = f
        .handover(json!({"studentId": child, "grantId": grant_id, "idChecked": true}))
        .await["releaseId"]
        .as_str()
        .unwrap()
        .to_owned();
    // B has a child, a visitor and a pass of its own.
    let theirs = f.child_in(B, "Theirs", "Child", Some("B-1")).await;
    f.world
        .post(
            "/v1/gate/visits",
            &f.owner_b,
            &json!({"visitorName": "B visitor", "purpose": "P"}),
        )
        .await;
    let alone = f.world.without_rls();
    for world in [&f.world, &alone] {
        let b = &f.owner_b;
        // Lists show nothing of A's.
        assert_eq!(
            world.get("/v1/gate/visits?show=all", b).await.body["total"],
            1
        );
        assert_eq!(
            world.get("/v1/gate/appointments", b).await.body["appointments"],
            json!([])
        );
        assert_eq!(
            world.get("/v1/gate/releases?show=today", b).await.body["releases"],
            json!([])
        );
        assert_eq!(
            world.get("/v1/gate/releases", b).await.body["releases"],
            json!([])
        );
        assert_eq!(
            world.get("/v1/pickups/permissions?show=all", b).await.body["total"],
            0
        );
        assert_eq!(
            world.get("/v1/pickups/children", b).await.body["children"]
                .as_array()
                .unwrap()
                .len(),
            1
        );
        let board = world.get("/v1/gate/today", b).await;
        assert_eq!(
            (
                board.body["inside"].clone(),
                board.body["expectedToday"].clone(),
                board.body["childrenOut"].clone(),
                board.body["openHolds"].clone()
            ),
            (json!(1), json!(0), json!(0), json!(0))
        );
        let log = world.get("/v1/gate/log", b).await;
        assert_eq!(log.body["total"], 1, "only B's own line");
        assert_eq!(
            world.get("/v1/gate/pickup/lookup?q=rani", b).await.body["children"],
            json!([])
        );
        assert_eq!(
            world.get("/v1/gate/pickup/lookup?q=omar", b).await.body["children"],
            json!([])
        );
        // A's records cannot be reached by id.
        for (path, body) in [
            (
                format!("/v1/gate/visits/{}/leave", visit["id"].as_str().unwrap()),
                json!({}),
            ),
            (
                format!("/v1/gate/appointments/{appointment}/cancel"),
                json!({}),
            ),
            (format!("/v1/gate/releases/{out}/return"), json!({})),
            (
                format!("/v1/gate/releases/{hold}/resolve"),
                json!({"resolution": "refused", "note": "x"}),
            ),
            (
                format!("/v1/pickups/permissions/{grant_id}/revoke"),
                json!({"note": "x"}),
            ),
        ] {
            let reply = world.post(&path, b, &body).await;
            assert_eq!(
                reply.status,
                StatusCode::NOT_FOUND,
                "{path}: {}",
                reply.body
            );
        }
        let pass = world
            .post(
                "/v1/gate/visits/arrive",
                b,
                &json!({"pass": issued["pass"]}),
            )
            .await;
        assert_eq!(pass.status, StatusCode::NOT_FOUND);
        assert_eq!(
            said(&pass),
            "That pass was not found. Check it, or sign the visitor in by hand."
        );
        let handover = world
            .post(
                "/v1/gate/pickup/release",
                b,
                &json!({"studentId": child, "name": "Parent P", "idChecked": true}),
            )
            .await;
        assert_eq!(
            (handover.status, said(&handover)),
            (StatusCode::NOT_FOUND, "That person is not on the register.")
        );
        let permit = world
            .post(
                "/v1/pickups/permissions",
                b,
                &json!({"studentId": child, "effect": "allow", "personName": "X"}),
            )
            .await;
        assert_eq!(permit.status, StatusCode::NOT_FOUND);
        let all = world
            .post(
                "/v1/pickups/permissions/guardians",
                b,
                &json!({"studentId": child}),
            )
            .await;
        assert_eq!(all.status, StatusCode::NOT_FOUND);
        // B cannot name one of A's guardians, or one of A's permissions, for its own child.
        let mother: String = sqlx::query_scalar("select id from guardian limit 1")
            .fetch_one(&f.world.owner)
            .await
            .unwrap();
        let guardian = world
            .post(
                "/v1/pickups/permissions",
                b,
                &json!({"studentId": theirs, "effect": "allow", "guardianId": mother}),
            )
            .await;
        assert_eq!(guardian.status, StatusCode::BAD_REQUEST);
        let picked = world
            .post(
                "/v1/gate/pickup/release",
                b,
                &json!({"studentId": theirs, "grantId": grant_id, "idChecked": true}),
            )
            .await;
        assert_eq!(picked.status, StatusCode::OK, "{}", picked.body);
        assert_eq!(
            picked.body["outcome"], "held",
            "a permission of another school authorises nobody"
        );
        assert_eq!(picked.body["reason"], "not_authorised");
        // Clear B's hold again so the next round starts as this one did.
        sqlx::query("delete from gate_release where workspace_id = $1")
            .bind(B)
            .execute(&f.world.owner)
            .await
            .unwrap();
        sqlx::query("delete from gate_event where workspace_id = $1 and kind <> 'visit.in'")
            .bind(B)
            .execute(&f.world.owner)
            .await
            .unwrap();
    }
    // Nothing of A's changed.
    assert_eq!(
        f.world
            .count("select count(*) from gate_visit where workspace_id = 'w-aaaaaaaa' and left_at is null")
            .await,
        1
    );
    let appointments = f.world.get("/v1/gate/appointments", &f.desk).await;
    assert_eq!(appointments.body["appointments"][0]["status"], "expected");
    let waiting: Value = f.world.get("/v1/gate/releases", &f.officer).await.body;
    assert_eq!(waiting["releases"].as_array().unwrap().len(), 1);
    assert_eq!(waiting["releases"][0]["outcome"], "held");
    let permissions = f.world.get("/v1/pickups/permissions", &f.admin).await;
    assert_eq!(permissions.body["total"], 1);
    assert!(permissions.body["permissions"][0]["revokedAt"].is_null());
}
