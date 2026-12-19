//! "is written with the action, so a refused action leaves no line", the other way round: a line of
//! the log that cannot be written takes its action with it.

use http::StatusCode;
use serde_json::json;

use super::Fx;

fn failed(reply: &super::Reply) {
    assert_eq!(
        reply.status,
        StatusCode::INTERNAL_SERVER_ERROR,
        "{}",
        reply.body
    );
    assert!(
        !reply.body.to_string().contains("forced"),
        "the database's words never reach the caller"
    );
}

pub(crate) async fn a_failure_keeps_nothing(f: &Fx) {
    let w = &f.world;
    // Everything the actions below act on, made while the log still works.
    let day = f.day(0).await;
    let inside = f.walk_in("Inside", json!({"badgeNo": "IN1"})).await.body["id"]
        .as_str()
        .unwrap()
        .to_owned();
    let issued = f.plan(&day, json!({"visitorName": "Expected"})).await;
    let (pass, appointment) = (
        issued["pass"].as_str().unwrap().to_owned(),
        issued["appointment"]["id"].as_str().unwrap().to_owned(),
    );
    let (child, _, grant) = f.authorised("Indu").await;
    let permission = grant["id"].as_str().unwrap().to_owned();
    let hold = {
        let child = f.child("Hold", "Nair", None).await;
        f.handover(json!({"studentId": child, "name": "Stranger", "idChecked": true}))
            .await["releaseId"]
            .as_str()
            .unwrap()
            .to_owned()
    };
    let (out_child, _, out_grant) = f.authorised("Out").await;
    let out = f
        .handover(json!({"studentId": out_child, "grantId": out_grant["id"], "idChecked": true}))
        .await["releaseId"]
        .as_str()
        .unwrap()
        .to_owned();
    let family = f.child("Family", "Nair", None).await;
    f.guardian_of(&family, "Mother M", "mother").await;
    let lines = f.world.count("select count(*) from gate_event").await;
    let counts = |sql: &'static str| async move { f.world.count(sql).await };
    let before = (
        counts("select count(*) from gate_visit").await,
        counts("select count(*) from gate_appointment").await,
        counts("select count(*) from gate_pickup_permission").await,
        counts("select count(*) from gate_release").await,
    );
    sqlx::raw_sql(
        "create function no_log() returns trigger language plpgsql as $$ begin raise exception 'forced'; end $$;
         create trigger no_log before insert on gate_event for each row execute function no_log();",
    )
    .execute(&f.world.owner)
    .await
    .unwrap();

    failed(&f.walk_in("Doomed", json!({"badgeNo": "D1"})).await);
    failed(
        &w.post(
            &format!("/v1/gate/visits/{inside}/leave"),
            &f.officer,
            &json!({}),
        )
        .await,
    );
    failed(
        &w.post(
            "/v1/gate/appointments",
            &f.desk,
            &json!({"visitorName": "Doomed", "purpose": "P", "expectedOn": day}),
        )
        .await,
    );
    failed(&f.arrive(&pass, json!({"badgeNo": "P1"})).await);
    failed(
        &w.post(
            &format!("/v1/gate/appointments/{appointment}/cancel"),
            &f.desk,
            &json!({}),
        )
        .await,
    );
    failed(
        &w.post(
            "/v1/pickups/permissions",
            &f.admin,
            &json!({"studentId": child, "effect": "allow", "personName": "Doomed"}),
        )
        .await,
    );
    failed(
        &w.post(
            "/v1/pickups/permissions/guardians",
            &f.admin,
            &json!({"studentId": family}),
        )
        .await,
    );
    failed(
        &w.post(
            &format!("/v1/pickups/permissions/{permission}/revoke"),
            &f.admin,
            &json!({"note": "Doomed"}),
        )
        .await,
    );
    failed(
        &f.release(json!({"studentId": child, "grantId": permission, "idChecked": true}))
            .await,
    );
    failed(
        &f.release(json!({"studentId": child, "name": "Stranger", "idChecked": true}))
            .await,
    );
    failed(
        &w.post(
            &format!("/v1/gate/releases/{hold}/resolve"),
            &f.admin,
            &json!({"resolution": "released", "note": "Doomed"}),
        )
        .await,
    );
    failed(
        &w.post(
            &format!("/v1/gate/releases/{out}/return"),
            &f.officer,
            &json!({}),
        )
        .await,
    );

    // Nothing moved: not a row, not a line.
    assert_eq!(
        f.world.count("select count(*) from gate_event").await,
        lines
    );
    let after = (
        counts("select count(*) from gate_visit").await,
        counts("select count(*) from gate_appointment").await,
        counts("select count(*) from gate_pickup_permission").await,
        counts("select count(*) from gate_release").await,
    );
    assert_eq!(after, before);
    assert_eq!(
        f.world
            .count("select count(*) from gate_visit where left_at is null")
            .await,
        1
    );
    let status: String = sqlx::query_scalar("select status from gate_appointment where id = $1")
        .bind(&appointment)
        .fetch_one(&f.world.owner)
        .await
        .unwrap();
    assert_eq!(status, "expected", "the pass is as good as it was");
    assert_eq!(
        f.world
            .count("select count(*) from gate_pickup_permission where revoked_at is not null")
            .await,
        0
    );
    let state: (String, Option<String>) =
        sqlx::query_as("select outcome, resolved_by from gate_release where id = $1")
            .bind(&hold)
            .fetch_one(&f.world.owner)
            .await
            .unwrap();
    assert_eq!(state, ("held".to_owned(), None));
    assert_eq!(
        f.world
            .count(&format!(
                "select count(*) from gate_release where id = '{out}' and returned_at is null"
            ))
            .await,
        1,
        "the child is still out"
    );
    // With the log mended the same actions go through.
    sqlx::query("drop trigger no_log on gate_event")
        .execute(&f.world.owner)
        .await
        .unwrap();
    assert_eq!(
        f.arrive(&pass, json!({"badgeNo": "P1"})).await.status,
        StatusCode::CREATED
    );
    assert_eq!(
        f.world.count("select count(*) from gate_event").await,
        lines + 1
    );
}
