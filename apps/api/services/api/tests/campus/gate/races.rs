//! The legacy spec's races: the database is made to fight itself, and the invariant is asserted,
//! never who wins.

use http::StatusCode;
use serde_json::json;

use super::{Fx, said, support::join_all, waits_for_row};

async fn slow(f: &Fx, table: &str, when: &str) {
    sqlx::raw_sql(sqlx::AssertSqlSafe(format!(
        "create function slow_{table}() returns trigger language plpgsql as $$ begin perform pg_sleep(0.1); return coalesce(new, old); end $$;
         create trigger slow_{table} {when} on {table} for each row execute function slow_{table}();"
    )))
    .execute(&f.world.owner)
    .await
    .unwrap();
}

pub(crate) async fn many_at_once(f: &Fx) {
    let w = &f.world;
    slow(f, "gate_visit", "before insert").await;
    // "hands one badge to only one of many visitors asking at once"
    let replies = join_all(8, |i| async move {
        f.walk_in(&format!("Visitor {i}"), json!({"badgeNo": "RACE"}))
            .await
    })
    .await;
    assert_eq!(
        replies
            .iter()
            .filter(|r| r.status == StatusCode::CREATED)
            .count(),
        1,
        "{:?}",
        replies
            .iter()
            .map(|r| r.body.to_string())
            .collect::<Vec<_>>()
    );
    assert!(
        replies
            .iter()
            .filter(|r| r.status != StatusCode::CREATED)
            .all(|r| r.status == StatusCode::CONFLICT
                && said(r) == "That badge is already on someone who is inside.")
    );
    assert_eq!(
        f.world
            .count("select count(*) from gate_visit where left_at is null")
            .await,
        1
    );
    assert_eq!(
        f.kinds().await,
        ["visit.in"],
        "a refused visit leaves no line"
    );

    // "lets only one of many officers use the same pass at once"
    let issued = f.plan(&f.day(0).await, json!({})).await;
    let pass = issued["pass"].as_str().unwrap().to_owned();
    let replies = join_all(8, |_| f.arrive(&pass, json!({}))).await;
    assert_eq!(
        replies
            .iter()
            .filter(|r| r.status == StatusCode::CREATED)
            .count(),
        1,
        "{:?}",
        replies
            .iter()
            .map(|r| r.body.to_string())
            .collect::<Vec<_>>()
    );
    assert!(
        replies
            .iter()
            .filter(|r| r.status != StatusCode::CREATED)
            .all(|r| r.status == StatusCode::CONFLICT
                && said(r) == "That pass has already been used.")
    );
    assert_eq!(
        f.world
            .count("select count(*) from gate_visit where appointment_id is not null")
            .await,
        1
    );

    // "hands over only one of many officers handing over the same child at once"
    slow(f, "gate_release", "before insert").await;
    let (child, _, grant) = f.authorised("Racer").await;
    let ask = json!({"studentId": child, "grantId": grant["id"], "idChecked": true});
    let replies = join_all(8, |_| f.release(ask.clone())).await;
    assert!(
        replies.iter().all(|r| r.status == StatusCode::OK),
        "{:?}",
        replies
            .iter()
            .map(|r| r.body.to_string())
            .collect::<Vec<_>>()
    );
    assert_eq!(
        replies
            .iter()
            .filter(|r| r.body["outcome"] == "released")
            .count(),
        1
    );
    assert_eq!(
        replies
            .iter()
            .filter(|r| r.body["outcome"] == "held")
            .count(),
        7
    );
    assert_eq!(
        f.world
            .count(&format!(
                "select count(*) from gate_release where student_id = '{child}' and outcome = 'released' and returned_at is null"
            ))
            .await,
        1
    );
    assert_eq!(
        f.world
            .count(&format!("select count(*) from gate_release where student_id = '{child}' and outcome = 'held'"))
            .await,
        1,
        "one hold stays open however many attempts followed the handover"
    );

    // "decides a hold once, even with two supervisors at once"
    let stranger = f.child("Rishi", "Nair", None).await;
    let hold = f
        .handover(json!({"studentId": stranger, "name": "Stranger Danger", "idChecked": true}))
        .await["releaseId"]
        .as_str()
        .unwrap()
        .to_owned();
    slow(f, "gate_event", "before insert").await;
    let hold = &hold;
    let replies = join_all(3, |i| async move {
        let (cookie, resolution) = if i == 1 {
            (&f.admin2, "refused")
        } else {
            (&f.admin, "released")
        };
        w.post(
            &format!("/v1/gate/releases/{hold}/resolve"),
            cookie,
            &json!({"resolution": resolution, "note": "Decided"}),
        )
        .await
    })
    .await;
    assert_eq!(
        replies
            .iter()
            .filter(|r| r.status == StatusCode::OK)
            .count(),
        1
    );
    assert!(
        replies
            .iter()
            .filter(|r| r.status != StatusCode::OK)
            .all(|r| r.status == StatusCode::CONFLICT
                && said(r) == "That hold has already been decided.")
    );
    assert_eq!(
        f.log("kind=release.resolved").await["total"],
        1,
        "one decision, one line"
    );

    // Two desks authorising the same child's guardians at once add each person once.
    let family = f.child("Chitra", "Nair", None).await;
    f.guardian_of(&family, "Mother M", "mother").await;
    f.guardian_of(&family, "Father F", "father").await;
    slow(f, "gate_pickup_permission", "before insert").await;
    let family = &family;
    let replies = join_all(4, |i| async move {
        w.post(
            "/v1/pickups/permissions/guardians",
            if i % 2 == 0 { &f.admin } else { &f.admin2 },
            &json!({"studentId": family}),
        )
        .await
    })
    .await;
    assert!(replies.iter().all(|r| r.status == StatusCode::CREATED));
    assert_eq!(
        f.world
            .count(&format!(
                "select count(*) from gate_pickup_permission where student_id = '{family}'"
            ))
            .await,
        2,
        "{:?}",
        replies
            .iter()
            .map(|r| r.body.to_string())
            .collect::<Vec<_>>()
    );

    // A permission withdrawn twice at once is withdrawn once.
    let made = f
        .permit(json!({"studentId": family, "effect": "allow", "personName": "Nanny N"}))
        .await;
    let id = made["id"].as_str().unwrap().to_owned();
    let id = &id;
    let replies = join_all(4, |_| async move {
        w.post(
            &format!("/v1/pickups/permissions/{id}/revoke"),
            &f.admin,
            &json!({"note": "Gone"}),
        )
        .await
    })
    .await;
    assert_eq!(
        replies
            .iter()
            .filter(|r| r.status == StatusCode::OK)
            .count(),
        1
    );
    assert_eq!(f.log("kind=permission.revoked").await["total"], 1);

    // A visitor signed out twice at once is signed out once, with one line.
    let visit = f.walk_in("Leaver", json!({})).await.body;
    let visit = &visit;
    let replies = join_all(4, |_| async move {
        w.post(
            &format!("/v1/gate/visits/{}/leave", visit["id"].as_str().unwrap()),
            &f.officer,
            &json!({}),
        )
        .await
    })
    .await;
    assert_eq!(
        replies
            .iter()
            .filter(|r| r.status == StatusCode::OK)
            .count(),
        1
    );
    assert_eq!(f.log("kind=visit.out").await["total"], 1);

    // A pass called off while it is being used: one of the two wins, never both.
    let issued = f
        .plan(&f.day(0).await, json!({"visitorName": "Contested"}))
        .await;
    let (pass, id) = (
        issued["pass"].as_str().unwrap().to_owned(),
        issued["appointment"]["id"].as_str().unwrap().to_owned(),
    );
    let (pass_ref, id_ref) = (&pass, &id);
    let replies = join_all(2, |i| async move {
        if i == 0 {
            f.arrive(pass_ref, json!({})).await
        } else {
            w.post(
                &format!("/v1/gate/appointments/{id_ref}/cancel"),
                &f.desk,
                &json!({}),
            )
            .await
        }
    })
    .await;
    assert_eq!(
        replies.iter().filter(|r| r.status.is_success()).count(),
        1,
        "{:?}",
        replies
            .iter()
            .map(|r| r.body.to_string())
            .collect::<Vec<_>>()
    );
    let state: String = sqlx::query_scalar("select status from gate_appointment where id = $1")
        .bind(&id)
        .fetch_one(&f.world.owner)
        .await
        .unwrap();
    let visits = f
        .world
        .count(&format!(
            "select count(*) from gate_visit where appointment_id = '{id}'"
        ))
        .await;
    assert_eq!(
        (state.as_str(), visits),
        if visits == 1 {
            ("used", 1)
        } else {
            ("cancelled", 0)
        }
    );
}

/// The rows each action takes first: while someone else has hold of the row, the action waits for
/// it, and carries on when it is let go.
pub(crate) async fn actions_take_their_row_first(f: &Fx) {
    let w = &f.world;
    // A handover takes hold of the child, so two officers take turns.
    let (child, _, grant) = f.authorised("Locked").await;
    let ask = json!({"studentId": child, "grantId": grant["id"], "idChecked": true});
    let reply = waits_for_row(f, "student", &child, f.release(ask)).await;
    assert_eq!(reply.body["outcome"], "released");
    // A decision takes hold of the hold, and of the child.
    let waiting = f.child("Waiting", "Nair", None).await;
    let hold = f
        .handover(json!({"studentId": waiting, "name": "Stranger", "idChecked": true}))
        .await["releaseId"]
        .as_str()
        .unwrap()
        .to_owned();
    let body = json!({"resolution": "refused", "note": "No"});
    let path = format!("/v1/gate/releases/{hold}/resolve");
    let reply = waits_for_row(f, "gate_release", &hold, w.post(&path, &f.admin, &body)).await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    let other = f.child("Waiting", "Two", None).await;
    let second = f
        .handover(json!({"studentId": other, "name": "Stranger", "idChecked": true}))
        .await["releaseId"]
        .as_str()
        .unwrap()
        .to_owned();
    let path = format!("/v1/gate/releases/{second}/resolve");
    let reply = waits_for_row(f, "student", &other, w.post(&path, &f.admin, &body)).await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    // Authorising a child's guardians takes hold of the child, so two desks do not add the same people.
    let family = f.child("Family", "Nair", None).await;
    f.guardian_of(&family, "Mother M", "mother").await;
    let reply = waits_for_row(
        f,
        "student",
        &family,
        w.post(
            "/v1/pickups/permissions/guardians",
            &f.admin,
            &json!({"studentId": family}),
        ),
    )
    .await;
    assert_eq!(reply.status, StatusCode::CREATED);
}
