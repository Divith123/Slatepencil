//! A write that cannot finish leaves nothing of itself behind: no half-made room, no resident
//! stranded between two beds, no stay ended without the leaves it calls off.

use http::StatusCode;
use serde_json::json;

use super::Fx;

async fn forbid(f: &Fx, when: &str, table: &str) {
    sqlx::raw_sql(sqlx::AssertSqlSafe(format!(
        "create function no_{table}() returns trigger language plpgsql as $$ begin raise exception 'forced'; end $$;
         create trigger no_{table} {when} on {table} for each row execute function no_{table}();"
    )))
    .execute(&f.world.owner)
    .await
    .unwrap();
}

async fn lift(f: &Fx, table: &str) {
    sqlx::raw_sql(sqlx::AssertSqlSafe(format!(
        "drop trigger no_{table} on {table}; drop function no_{table}();"
    )))
    .execute(&f.world.owner)
    .await
    .unwrap();
}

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
    let h = f.hostel(3, "BLK").await;
    let mover = f.student("Mover").await;
    let stay = f.housed(&mover, &h.beds[0]).await;
    let stay_id = stay["id"].as_str().unwrap().to_owned();
    let leave = f.ask_leave(&mover, 3, 5).await;
    let leave_id = leave.body["id"].as_str().unwrap().to_owned();
    let newcomer = f.student("Newcomer").await;

    // A move whose new stay cannot be begun does not end the old one.
    forbid(f, "before insert", "hostel_allocation").await;
    let reply = w
        .post(
            &format!("/v1/hostel/allocations/{stay_id}/move"),
            &f.admin,
            &json!({"bedId": h.beds[1]}),
        )
        .await;
    failed(&reply);
    assert_eq!(
        f.open_stays(&h.beds[0]).await,
        1,
        "the resident did not lose their bed"
    );
    assert_eq!(
        f.world
            .count("select count(*) from hostel_allocation")
            .await,
        1
    );
    failed(&f.check_in(&newcomer, &h.beds[2]).await);
    assert_eq!(
        f.world
            .count("select count(*) from hostel_allocation")
            .await,
        1
    );
    lift(f, "hostel_allocation").await;

    // Ending a stay is not half done: the leaves it calls off and the stay stand or fall together.
    forbid(f, "before update", "hostel_leave").await;
    let reply = w
        .post(
            &format!("/v1/hostel/allocations/{stay_id}/end"),
            &f.admin,
            &json!({}),
        )
        .await;
    failed(&reply);
    assert_eq!(f.open_stays(&h.beds[0]).await, 1, "the stay was not ended");
    let status: String = sqlx::query_scalar("select status from hostel_leave where id = $1")
        .bind(&leave_id)
        .fetch_one(&f.world.owner)
        .await
        .unwrap();
    assert_eq!(status, "requested");
    // Nor is a decision: the leave is as it was.
    let reply = w
        .post(
            &format!("/v1/hostel/leaves/{leave_id}/decision"),
            &f.admin,
            &json!({"decision": "approve"}),
        )
        .await;
    failed(&reply);
    let reply = w
        .post(
            &format!("/v1/hostel/leaves/{leave_id}/cancel"),
            &f.admin,
            &json!({}),
        )
        .await;
    failed(&reply);
    lift(f, "hostel_leave").await;

    // A leave that cannot be written is not asked for.
    forbid(f, "before insert", "hostel_leave").await;
    let reply = f.ask_leave(&mover, 10, 12).await;
    failed(&reply);
    assert_eq!(f.world.count("select count(*) from hostel_leave").await, 1);
    lift(f, "hostel_leave").await;

    // A room whose beds cannot be made is not made.
    forbid(f, "before insert", "hostel_bed").await;
    let reply = w
        .post(
            "/v1/hostel/rooms",
            &f.admin,
            &json!({"buildingId": h.building, "label": "202", "beds": 4}),
        )
        .await;
    failed(&reply);
    assert_eq!(
        f.world
            .count(&format!(
                "select count(*) from hostel_room where building_id = '{}'",
                h.building
            ))
            .await,
        1,
        "no room without its beds"
    );
    lift(f, "hostel_bed").await;

    // A change that cannot be written changes nothing else either.
    forbid(f, "before update", "hostel_building").await;
    let reply = w
        .patch(
            &format!("/v1/hostel/buildings/{}", h.building),
            &f.admin,
            &json!({"name": "Renamed"}),
        )
        .await;
    failed(&reply);
    assert_eq!(f.buildings().await[0]["name"], "Block BLK");
    lift(f, "hostel_building").await;

    // A mark that cannot be written is not half made.
    forbid(f, "before insert", "hostel_roll_call").await;
    let reply = w
        .post(
            "/v1/hostel/roll-call",
            &f.admin,
            &json!({"studentId": mover, "status": "present"}),
        )
        .await;
    failed(&reply);
    assert_eq!(
        f.world.count("select count(*) from hostel_roll_call").await,
        0
    );
    lift(f, "hostel_roll_call").await;

    // With the triggers gone, the same requests go through.
    let retry = w
        .post(
            &format!("/v1/hostel/allocations/{stay_id}/move"),
            &f.admin,
            &json!({"bedId": h.beds[1]}),
        )
        .await;
    assert_eq!(retry.status, StatusCode::OK, "{}", retry.body);
    assert_eq!(f.open_stays(&h.beds[0]).await, 0);
    assert_eq!(f.open_stays(&h.beds[1]).await, 1);
}
