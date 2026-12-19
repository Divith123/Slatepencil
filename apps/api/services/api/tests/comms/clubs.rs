//! Clubs end to end: the real router and SQL on a private PostgreSQL, as the unprivileged role.
//! A club's name is its own among live clubs, its limit is never below the students in it, a
//! student joins once, an archived club is a record nobody changes, and another institution's
//! clubs and students are never reachable.

#![allow(
    clippy::cloned_ref_to_slice_refs,
    clippy::items_after_statements,
    clippy::needless_pass_by_value,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::too_many_lines
)]

#[path = "../kits/comms/mod.rs"]
mod kit;
#[path = "../support/mod.rs"]
mod support;

use http::StatusCode;
use kit::{A, Fx, Person, calm, fail_inserts, send, slow_inserts, uuid};
use persistence::testing::TempPostgres;
use serde_json::{Value, json};
use support::{Reply, join_all};

async fn club(fx: &Fx, by: &Person, body: Value) -> Reply {
    fx.world.post("/v1/clubs", &by.cookie, &body).await
}

async fn made(fx: &Fx, name: &str, over: Value) -> String {
    let mut body = json!({"name": name});
    for (key, value) in over.as_object().unwrap() {
        body[key] = value.clone();
    }
    let reply = club(fx, &fx.desk, body).await;
    assert_eq!(reply.status, StatusCode::CREATED, "{}", reply.body);
    reply.body["club"]["id"].as_str().unwrap().to_owned()
}

async fn join(fx: &Fx, club: &str, student: &str, role: Value) -> Reply {
    let mut body = json!({"studentId": student});
    if !role.is_null() {
        body["role"] = role;
    }
    fx.world
        .post(&format!("/v1/clubs/{club}/members"), &fx.desk.cookie, &body)
        .await
}

async fn one(fx: &Fx, id: &str) -> Value {
    let reply = fx
        .world
        .get(&format!("/v1/clubs/{id}"), &fx.desk.cookie)
        .await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    reply.body["club"].clone()
}

async fn pupil(fx: &Fx, n: u32) -> String {
    let id = uuid(6, n);
    sqlx::query("insert into student (id, workspace_id, first_name, last_name, class_id) values ($1, $2, $3, 'Nair', $4)")
        .bind(&id)
        .bind(A)
        .bind(format!("Kid{n:02}"))
        .bind(&fx.class_a)
        .execute(&fx.world.owner)
        .await
        .unwrap();
    id
}

async fn writing_a_club_says_what_is_missing(fx: &Fx) {
    let refused = |body: Value, said: &'static str| async move {
        let reply = club(fx, &fx.desk, body).await;
        assert_eq!(reply.status, StatusCode::BAD_REQUEST, "{}", reply.body);
        assert!(
            reply.body["detail"].as_str().unwrap().contains(said),
            "{}",
            reply.body
        );
    };
    refused(json!({"name": "  "}), "name").await;
    refused(json!({"name": "x".repeat(81)}), "80").await;
    refused(json!({"name": "Chess", "capacity": 0}), "from 1 to").await;
    refused(json!({"name": "Chess", "meets": "x".repeat(121)}), "120").await;
    refused(
        json!({"name": "Chess", "advisorId": uuid(9, 1)}),
        "member of staff",
    )
    .await;
    refused(
        json!({"name": "Chess", "advisorId": "nope"}),
        "member of staff",
    )
    .await;
    assert_eq!(
        fx.world.count("select count(*) from club").await,
        0,
        "no refused request left a club"
    );
    let advisor = uuid(8, 1);
    sqlx::query("insert into staff_member (id, workspace_id, first_name, last_name) values ($1, $2, 'Meera', 'Das')")
        .bind(&advisor)
        .bind(A)
        .execute(&fx.world.owner)
        .await
        .unwrap();
    let ok = club(fx, &fx.desk, json!({"name": "  Chess   club ", "meets": "Fridays", "capacity": 20, "advisorId": advisor})).await;
    assert_eq!(ok.status, StatusCode::CREATED, "{}", ok.body);
    let c = &ok.body["club"];
    assert_eq!(
        (
            c["name"].as_str(),
            c["advisorName"].as_str(),
            c["capacity"].as_i64(),
            c["members"].as_i64(),
            c["status"].as_str()
        ),
        (
            Some("Chess club"),
            Some("Meera Das"),
            Some(20),
            Some(0),
            Some("active")
        )
    );
}

async fn a_name_belongs_to_one_live_club(fx: &Fx) {
    let id = made(fx, "Drama", json!({})).await;
    let same = club(fx, &fx.desk, json!({"name": "  DRAMA "})).await;
    assert_eq!(
        (same.status, same.code()),
        (StatusCode::CONFLICT, "club-name-taken"),
        "case and spacing do not make a new name"
    );
    let other = made(fx, "Debate", json!({})).await;
    let rename = fx
        .world
        .patch(
            &format!("/v1/clubs/{other}"),
            &fx.desk.cookie,
            &json!({"name": "drama"}),
        )
        .await;
    assert_eq!(
        (rename.status, rename.code()),
        (StatusCode::CONFLICT, "club-name-taken")
    );
    assert_eq!(
        one(fx, &other).await["name"],
        json!("Debate"),
        "the refused rename changed nothing"
    );
    let kept = fx
        .world
        .patch(
            &format!("/v1/clubs/{id}"),
            &fx.desk.cookie,
            &json!({"name": "DRAMA"}),
        )
        .await;
    assert_eq!(
        kept.status,
        StatusCode::OK,
        "a club may change the case of its own name: {}",
        kept.body
    );
    let gone = fx
        .world
        .delete(&format!("/v1/clubs/{id}"), &fx.admin.cookie)
        .await;
    assert_eq!(gone.status, StatusCode::OK);
    assert_eq!(
        club(fx, &fx.desk, json!({"name": "Drama"})).await.status,
        StatusCode::CREATED,
        "an archived club frees its name"
    );
}

async fn students_join_once_and_the_limit_holds(fx: &Fx) {
    let id = made(fx, "Robotics", json!({"capacity": 2})).await;
    let (a, b, c) = (pupil(fx, 1).await, pupil(fx, 2).await, pupil(fx, 3).await);
    let first = join(fx, &id, &a, Value::Null).await;
    assert_eq!(first.status, StatusCode::CREATED, "{}", first.body);
    assert_eq!(first.body["members"][0]["role"], json!("member"));
    assert_eq!(first.body["members"][0]["name"], json!("Kid01 Nair"));
    let again = join(fx, &id, &a, Value::Null).await;
    assert_eq!(
        again.status,
        StatusCode::OK,
        "joining twice changes nothing"
    );
    assert_eq!(
        fx.world
            .count(&format!(
                "select count(*) from club_member where club_id = '{id}'"
            ))
            .await,
        1
    );
    let captain = join(fx, &id, &b, json!("captain")).await;
    assert_eq!(captain.status, StatusCode::CREATED);
    assert_eq!(
        captain.body["members"][0]["role"],
        json!("captain"),
        "office holders come first"
    );
    let full = join(fx, &id, &c, Value::Null).await;
    assert_eq!(
        (full.status, full.code()),
        (StatusCode::CONFLICT, "club-full")
    );
    let below = fx
        .world
        .patch(
            &format!("/v1/clubs/{id}"),
            &fx.desk.cookie,
            &json!({"capacity": 1}),
        )
        .await;
    assert_eq!(
        (below.status, below.code()),
        (StatusCode::CONFLICT, "capacity-below-members")
    );
    assert_eq!(one(fx, &id).await["members"].as_i64(), Some(2));
    assert_eq!(
        join(fx, &id, &c, json!("president")).await.status,
        StatusCode::BAD_REQUEST
    );
    assert_eq!(
        join(fx, &id, "nope", Value::Null).await.status,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        join(fx, &id, &fx.chitra, Value::Null).await.status,
        StatusCode::NOT_FOUND,
        "another institution's student is not found"
    );
    sqlx::query("update student set status = 'left' where id = $1")
        .bind(&c)
        .execute(&fx.world.owner)
        .await
        .unwrap();
    let wide = fx
        .world
        .patch(
            &format!("/v1/clubs/{id}"),
            &fx.desk.cookie,
            &json!({"capacity": null}),
        )
        .await;
    assert_eq!(wide.status, StatusCode::OK);
    let left = join(fx, &id, &c, Value::Null).await;
    assert_eq!(
        left.status,
        StatusCode::CONFLICT,
        "a student who has left cannot join: {}",
        left.body
    );
    let role = fx
        .world
        .patch(
            &format!("/v1/clubs/{id}/members/{a}"),
            &fx.desk.cookie,
            &json!({"role": "secretary"}),
        )
        .await;
    assert_eq!(role.status, StatusCode::OK, "{}", role.body);
    assert_eq!(
        role.body["members"]
            .as_array()
            .unwrap()
            .iter()
            .find(|m| m["studentId"] == json!(a))
            .unwrap()["role"],
        json!("secretary")
    );
    assert_eq!(
        fx.world
            .patch(
                &format!("/v1/clubs/{id}/members/{a}"),
                &fx.desk.cookie,
                &json!({"role": "boss"})
            )
            .await
            .status,
        StatusCode::BAD_REQUEST
    );
    assert_eq!(
        fx.world
            .patch(
                &format!("/v1/clubs/{id}/members/{c}"),
                &fx.desk.cookie,
                &json!({"role": "member"})
            )
            .await
            .status,
        StatusCode::NOT_FOUND,
        "someone who is not in the club"
    );
    let out = fx
        .world
        .delete(&format!("/v1/clubs/{id}/members/{a}"), &fx.desk.cookie)
        .await;
    assert_eq!(out.status, StatusCode::OK, "{}", out.body);
    assert_eq!(
        fx.world
            .delete(&format!("/v1/clubs/{id}/members/{a}"), &fx.desk.cookie)
            .await
            .status,
        StatusCode::NOT_FOUND
    );
    assert_eq!(one(fx, &id).await["members"].as_i64(), Some(1));
    let kinds: Vec<String> = sqlx::query_scalar("select kind from record_activity where target_id = $1 and kind like 'club.%' order by created_at, id")
        .bind(&a)
        .fetch_all(&fx.world.owner)
        .await
        .unwrap();
    assert_eq!(
        kinds,
        ["club.joined", "club.role", "club.left"],
        "the student's own record tells the story in order"
    );
}

async fn the_last_places_go_to_those_who_ask_first(fx: &Fx) {
    let id = made(fx, "Choir", json!({"capacity": 3})).await;
    let kids: Vec<String> = join_all(8, |n| pupil(fx, 50 + u32::try_from(n).unwrap())).await;
    slow_inserts(&fx.world, "club_member", 0.2).await;
    let replies = join_all(8, |n| join(fx, &id, &kids[n], Value::Null)).await;
    calm(&fx.world, "club_member").await;
    let ok = replies
        .iter()
        .filter(|r| r.status == StatusCode::CREATED)
        .count();
    let full = replies
        .iter()
        .filter(|r| r.status == StatusCode::CONFLICT && r.code() == "club-full")
        .count();
    assert_eq!(
        (ok, full),
        (3, 5),
        "eight asked for three places: {:?}",
        replies.iter().map(|r| r.status).collect::<Vec<_>>()
    );
    assert_eq!(
        fx.world
            .count(&format!(
                "select count(*) from club_member where club_id = '{id}'"
            ))
            .await,
        3
    );
    let twin = made(fx, "Twins", json!({})).await;
    let kid = pupil(fx, 70).await;
    let same = join_all(5, |_| join(fx, &twin, &kid, Value::Null)).await;
    assert_eq!(
        same.iter()
            .filter(|r| r.status == StatusCode::CREATED)
            .count(),
        1
    );
    assert!(
        same.iter()
            .all(|r| matches!(r.status, StatusCode::CREATED | StatusCode::OK)),
        "five sends for one student made one entry"
    );
}

async fn an_archived_club_is_a_record_nobody_changes(fx: &Fx) {
    let id = made(fx, "Old club", json!({})).await;
    let kid = pupil(fx, 80).await;
    join(fx, &id, &kid, Value::Null).await;
    let owner_only = fx
        .world
        .delete(&format!("/v1/clubs/{id}"), &fx.desk.cookie)
        .await;
    assert_eq!(
        owner_only.status,
        StatusCode::FORBIDDEN,
        "closing a club needs the delete permission"
    );
    assert_eq!(
        fx.world
            .delete(&format!("/v1/clubs/{id}"), &fx.admin.cookie)
            .await
            .status,
        StatusCode::OK
    );
    assert_eq!(one(fx, &id).await["status"], json!("archived"));
    assert_eq!(
        fx.world
            .count(&format!(
                "select count(*) from club_member where club_id = '{id}'"
            ))
            .await,
        1,
        "archiving keeps who belonged"
    );
    for reply in [
        fx.world
            .delete(&format!("/v1/clubs/{id}"), &fx.admin.cookie)
            .await,
        fx.world
            .patch(
                &format!("/v1/clubs/{id}"),
                &fx.desk.cookie,
                &json!({"meets": "Mondays"}),
            )
            .await,
        join(fx, &id, &pupil(fx, 81).await, Value::Null).await,
        fx.world
            .patch(
                &format!("/v1/clubs/{id}/members/{kid}"),
                &fx.desk.cookie,
                &json!({"role": "captain"}),
            )
            .await,
        fx.world
            .delete(&format!("/v1/clubs/{id}/members/{kid}"), &fx.desk.cookie)
            .await,
    ] {
        assert_eq!(
            (reply.status, reply.code()),
            (StatusCode::CONFLICT, "club-archived"),
            "{}",
            reply.body
        );
    }
    let list = fx.world.get("/v1/clubs", &fx.desk.cookie).await;
    let names: Vec<&str> = list.body["clubs"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| c["name"].as_str().unwrap())
        .collect();
    assert_eq!(
        names.last(),
        Some(&"Old club"),
        "live clubs first, archived ones last"
    );
}

async fn an_event_can_belong_to_a_live_club_only(fx: &Fx) {
    let live = made(fx, "Quiz club", json!({})).await;
    let closed = made(fx, "Closed club", json!({})).await;
    fx.world
        .delete(&format!("/v1/clubs/{closed}"), &fx.admin.cookie)
        .await;
    let body = |club: &str| json!({"title": "Club night", "startsOn": "2099-01-01", "endsOn": "2099-01-01", "clubId": club});
    let ok = fx
        .world
        .post("/v1/events", &fx.desk.cookie, &body(&live))
        .await;
    assert_eq!(ok.status, StatusCode::CREATED, "{}", ok.body);
    assert_eq!(
        (
            ok.body["event"]["club"]["id"].as_str(),
            ok.body["event"]["club"]["name"].as_str()
        ),
        (Some(live.as_str()), Some("Quiz club"))
    );
    let id = ok.body["event"]["id"].as_str().unwrap().to_owned();
    assert_eq!(
        fx.world
            .post("/v1/events", &fx.desk.cookie, &body(&closed))
            .await
            .status,
        StatusCode::BAD_REQUEST,
        "an archived club takes no new events"
    );
    let listed = fx
        .world
        .get(&format!("/v1/events?clubId={live}"), &fx.desk.cookie)
        .await;
    assert_eq!(listed.body["total"].as_i64(), Some(1));
    let moved = fx
        .world
        .patch(
            &format!("/v1/events/{id}"),
            &fx.desk.cookie,
            &json!({"clubId": null}),
        )
        .await;
    assert_eq!(
        (moved.status, moved.body["event"]["club"].clone()),
        (StatusCode::OK, Value::Null)
    );
}

async fn the_roles_decide_who_may_do_what(fx: &Fx) {
    let id = made(fx, "Roles club", json!({})).await;
    let kid = pupil(fx, 90).await;
    for (who, label, may) in [
        (&fx.owner, "owner", true),
        (&fx.admin, "admin", true),
        (&fx.author, "teacher", true),
        (&fx.desk, "front desk", true),
        (&fx.accountant, "accountant", false),
        (&fx.reader, "staff", false),
        (&fx.gate, "gate", false),
    ] {
        assert_eq!(
            fx.world.get("/v1/clubs", &who.cookie).await.status,
            StatusCode::OK,
            "{label} may read clubs"
        );
        let new = club(fx, who, json!({"name": format!("By {label}")})).await;
        assert_eq!(
            new.status == StatusCode::CREATED,
            may,
            "{label}: {}",
            new.body
        );
        let join = fx
            .world
            .post(
                &format!("/v1/clubs/{id}/members"),
                &who.cookie,
                &json!({"studentId": kid}),
            )
            .await;
        assert_eq!(
            join.status == StatusCode::FORBIDDEN,
            !may,
            "{label}: {}",
            join.body
        );
    }
    for parent in [&fx.mother, &fx.father] {
        assert_eq!(
            fx.world.get("/v1/clubs", &parent.cookie).await.status,
            StatusCode::FORBIDDEN
        );
    }
    assert_eq!(
        fx.world.get("/v1/clubs", "").await.status,
        StatusCode::UNAUTHORIZED
    );
}

async fn another_institution_finds_nothing_and_changes_nothing(fx: &Fx) {
    let mine = made(fx, "Ours alone", json!({})).await;
    let kid = pupil(fx, 95).await;
    join(fx, &mine, &kid, Value::Null).await;
    let theirs = club(fx, &fx.owner_b, json!({"name": "Ours alone"})).await;
    assert_eq!(
        theirs.status,
        StatusCode::CREATED,
        "the same name in another institution is fine: {}",
        theirs.body
    );
    let list = fx.world.get("/v1/clubs", &fx.owner_b.cookie).await;
    assert_eq!(list.body["clubs"].as_array().unwrap().len(), 1);
    assert_ne!(list.body["clubs"][0]["id"], json!(mine));
    for (method, path, body) in [
        ("GET", format!("/v1/clubs/{mine}"), json!({})),
        (
            "PATCH",
            format!("/v1/clubs/{mine}"),
            json!({"name": "Taken"}),
        ),
        ("DELETE", format!("/v1/clubs/{mine}"), json!({})),
        ("GET", format!("/v1/clubs/{mine}/members"), json!({})),
        (
            "POST",
            format!("/v1/clubs/{mine}/members"),
            json!({"studentId": fx.chitra}),
        ),
        (
            "PATCH",
            format!("/v1/clubs/{mine}/members/{kid}"),
            json!({"role": "captain"}),
        ),
        (
            "DELETE",
            format!("/v1/clubs/{mine}/members/{kid}"),
            json!({}),
        ),
    ] {
        let reply = send(&fx.world, method, &path, &fx.owner_b.cookie, &body).await;
        assert_eq!(
            reply.status,
            StatusCode::NOT_FOUND,
            "{method} {path}: {}",
            reply.body
        );
    }
    let theirs_id = theirs.body["club"]["id"].as_str().unwrap().to_owned();
    assert_eq!(
        join(fx, &theirs_id, &kid, Value::Null).await.status,
        StatusCode::NOT_FOUND,
        "this school's desk cannot reach another school's club"
    );
    let alone = fx.world.without_rls();
    assert_eq!(
        alone
            .get(&format!("/v1/clubs/{mine}"), &fx.owner_b.cookie)
            .await
            .status,
        StatusCode::NOT_FOUND,
        "the application isolates without the database's help"
    );
    for (method, path, body) in [
        (
            "PATCH",
            format!("/v1/clubs/{mine}"),
            json!({"name": "Taken"}),
        ),
        ("DELETE", format!("/v1/clubs/{mine}"), json!({})),
        (
            "POST",
            format!("/v1/clubs/{mine}/members"),
            json!({"studentId": fx.chitra}),
        ),
        (
            "POST",
            format!("/v1/clubs/{theirs_id}/members"),
            json!({"studentId": kid}),
        ),
        (
            "PATCH",
            format!("/v1/clubs/{mine}/members/{kid}"),
            json!({"role": "captain"}),
        ),
        (
            "DELETE",
            format!("/v1/clubs/{mine}/members/{kid}"),
            json!({}),
        ),
    ] {
        let reply = send(&alone, method, &path, &fx.owner_b.cookie, &body).await;
        assert_eq!(
            reply.status,
            StatusCode::NOT_FOUND,
            "without the database's help, {method} {path}: {}",
            reply.body
        );
    }
    assert_eq!(
        fx.world
            .count(&format!("select count(*) from club_member where club_id = '{theirs_id}' or student_id = '{}'", fx.chitra))
            .await,
        0,
        "no membership crossed between the institutions"
    );
    assert_eq!(one(fx, &mine).await["members"].as_i64(), Some(1));
}

async fn a_failure_undoes_the_whole_request(fx: &Fx) {
    let id = made(fx, "Atomic club", json!({})).await;
    let kid = pupil(fx, 99).await;
    fail_inserts(&fx.world, "record_activity").await;
    let failed = join(fx, &id, &kid, Value::Null).await;
    let lost = club(fx, &fx.desk, json!({"name": "Never made"})).await;
    calm(&fx.world, "record_activity").await;
    assert_eq!(
        (failed.status, lost.status),
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            StatusCode::INTERNAL_SERVER_ERROR
        )
    );
    assert_eq!(
        fx.world
            .count(&format!(
                "select count(*) from club_member where club_id = '{id}'"
            ))
            .await,
        0,
        "no membership without its entry on the record"
    );
    assert_eq!(
        fx.world
            .count("select count(*) from club where name = 'Never made'")
            .await,
        0
    );
    assert_eq!(
        join(fx, &id, &kid, Value::Null).await.status,
        StatusCode::CREATED,
        "and it works once the fault is gone"
    );
}

#[tokio::test]
async fn clubs_end_to_end() {
    let server = TempPostgres::start().await.unwrap();
    let fx = kit::school(&server).await;
    writing_a_club_says_what_is_missing(&fx).await;
    a_name_belongs_to_one_live_club(&fx).await;
    students_join_once_and_the_limit_holds(&fx).await;
    the_last_places_go_to_those_who_ask_first(&fx).await;
    an_archived_club_is_a_record_nobody_changes(&fx).await;
    an_event_can_belong_to_a_live_club_only(&fx).await;
    the_roles_decide_who_may_do_what(&fx).await;
    another_institution_finds_nothing_and_changes_nothing(&fx).await;
    a_failure_undoes_the_whole_request(&fx).await;
}
