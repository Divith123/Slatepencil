//! Notices end to end: the real router and SQL on a private PostgreSQL, as the unprivileged role.
//! Each case repeats something the legacy `notice-receipts.e2e-spec.ts` and `notices.service.ts`
//! promise: a notice that asks to be confirmed, who it is addressed to, confirming particular
//! words, who has read it, and reminding those who have not (queued, never sent from a request).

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
use kit::{Fx, Person, calm, fail_inserts, slow_inserts, uuid};
use persistence::testing::TempPostgres;
use serde_json::{Value, json};
use support::{Reply, join_all};

fn with(mut base: Value, over: Value) -> Value {
    for (key, value) in over.as_object().unwrap() {
        base[key] = value.clone();
    }
    base
}

/// Writes a notice as `by` and returns its id.
async fn write(fx: &Fx, by: &Person, over: Value) -> String {
    let body = with(
        json!({"title": "Sports day moves", "body": "Sports day is now on Friday.",
               "audience": "all", "requireAcknowledgement": true, "publish": true}),
        over,
    );
    let reply = fx.world.post("/v1/notices", &by.cookie, &body).await;
    assert_eq!(reply.status, StatusCode::CREATED, "{}", reply.body);
    reply.body["notice"]["id"].as_str().unwrap().to_owned()
}

async fn notice(fx: &Fx, by: &Person, id: &str) -> Value {
    let reply = fx.world.get(&format!("/v1/notices/{id}"), &by.cookie).await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    reply.body["notice"].clone()
}

async fn portal_confirm(fx: &Fx, parent: &Person, id: &str) -> Reply {
    fx.world
        .post(
            &format!("/v1/portal/notices/{id}/acknowledge"),
            &parent.cookie,
            &json!({}),
        )
        .await
}

async fn reach(fx: &Fx, by: &Person, id: &str, query: &str) -> Reply {
    fx.world
        .get(&format!("/v1/notices/{id}/reach{query}"), &by.cookie)
        .await
}

async fn receipts(fx: &Fx, id: &str) -> i64 {
    fx.world
        .count(&format!(
            "select count(*) from notice_receipt where notice_id = '{id}'"
        ))
        .await
}

async fn post_as(fx: &Fx, path: &str, who: &Person, body: Value) -> Reply {
    fx.world.post(path, &who.cookie, &body).await
}

async fn patch_as(fx: &Fx, path: &str, who: &Person, body: Value) -> Reply {
    fx.world.patch(path, &who.cookie, &body).await
}

async fn patch_notice(fx: &Fx, id: &str, who: &Person, body: Value) -> Reply {
    patch_as(fx, &format!("/v1/notices/{id}"), who, body).await
}

fn detail(reply: &Reply) -> &str {
    reply.body["detail"].as_str().unwrap_or_default()
}

/// A notice for the team asks the team, and only until they have confirmed.
async fn a_notice_for_the_team_asks_until_confirmed(fx: &Fx) {
    let id = write(fx, &fx.author, json!({"audience": "staff"})).await;
    let written = notice(fx, &fx.author, &id).await;
    assert_eq!(
        (
            written["requireAcknowledgement"].clone(),
            written["revision"].clone()
        ),
        (json!(true), json!(1))
    );
    assert_eq!(notice(fx, &fx.other, &id).await["asksMe"], json!(true));

    let confirmed = fx
        .world
        .post(
            &format!("/v1/notices/{id}/acknowledge"),
            &fx.other.cookie,
            &json!({}),
        )
        .await;
    assert_eq!(confirmed.status, StatusCode::OK, "{}", confirmed.body);
    assert_eq!(confirmed.body["notice"]["asksMe"], json!(false));
    assert!(confirmed.body["notice"]["acknowledgedAt"].is_string());
    assert_eq!(
        notice(fx, &fx.accountant, &id).await["asksMe"],
        json!(true),
        "someone else on the team is still asked"
    );
}

/// A notice for guardians does not ask the team, and the team cannot confirm it.
async fn a_notice_for_guardians_does_not_ask_the_team(fx: &Fx) {
    let id = write(fx, &fx.author, json!({"audience": "guardians"})).await;
    assert_eq!(notice(fx, &fx.other, &id).await["asksMe"], json!(false));
    let confirmed = fx
        .world
        .post(
            &format!("/v1/notices/{id}/acknowledge"),
            &fx.other.cookie,
            &json!({}),
        )
        .await;
    assert_eq!(
        (confirmed.status, confirmed.code()),
        (StatusCode::NOT_FOUND, "not-found")
    );
    assert_eq!(detail(&confirmed), "That {notice} was not found.");
}

/// Confirming twice leaves one receipt with the first moment; three people at once leave one each.
async fn confirming_is_once_and_safe_to_repeat(fx: &Fx) {
    let id = write(fx, &fx.author, json!({"audience": "guardians"})).await;
    assert_eq!(
        portal_confirm(fx, &fx.mother, &id).await.status,
        StatusCode::NO_CONTENT
    );
    let first: String = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
        "select acknowledged_at::text from notice_receipt where notice_id = '{id}'"
    )))
    .fetch_one(&fx.world.owner)
    .await
    .unwrap();
    assert_eq!(
        portal_confirm(fx, &fx.mother, &id).await.status,
        StatusCode::NO_CONTENT
    );
    let again: String = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
        "select acknowledged_at::text from notice_receipt where notice_id = '{id}'"
    )))
    .fetch_one(&fx.world.owner)
    .await
    .unwrap();
    assert_eq!(
        (receipts(fx, &id).await, again),
        (1, first),
        "confirming again changes nothing, not even the time"
    );

    let racing = write(fx, &fx.author, json!({"audience": "guardians"})).await;
    slow_inserts(&fx.world, "notice_receipt", 0.3).await;
    let replies = join_all(3, |n| {
        let parent = if n == 2 { &fx.father } else { &fx.mother };
        portal_confirm(fx, parent, &racing)
    })
    .await;
    calm(&fx.world, "notice_receipt").await;
    assert!(
        replies.iter().all(|r| r.status == StatusCode::NO_CONTENT),
        "{:?}",
        replies.iter().map(|r| r.status).collect::<Vec<_>>()
    );
    let who: Vec<String> = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
        "select user_id from notice_receipt where notice_id = '{racing}' order by 1"
    )))
    .fetch_all(&fx.world.owner)
    .await
    .unwrap();
    assert_eq!(
        who,
        [fx.father.user.clone(), fx.mother.user.clone()],
        "one receipt each, whoever won"
    );
}

async fn a_notice_that_does_not_ask_cannot_be_confirmed(fx: &Fx) {
    let id = write(
        fx,
        &fx.author,
        json!({"audience": "guardians", "requireAcknowledgement": false}),
    )
    .await;
    let reply = portal_confirm(fx, &fx.mother, &id).await;
    assert_eq!(
        (reply.status, reply.code()),
        (StatusCode::CONFLICT, "does-not-ask")
    );
    assert_eq!(
        detail(&reply),
        "That {notice} does not ask to be confirmed."
    );
}

/// Families of the classes it names, and no others.
async fn a_notice_reaches_only_the_classes_it_names(fx: &Fx) {
    let id = write(
        fx,
        &fx.author,
        json!({"audience": "guardians", "classIds": [fx.class_a]}),
    )
    .await;
    let ids = |reply: Reply| -> Vec<String> {
        reply.body["notices"]
            .as_array()
            .unwrap()
            .iter()
            .map(|n| n["id"].as_str().unwrap().to_owned())
            .collect()
    };
    assert!(ids(fx.world.get("/v1/portal/notices", &fx.mother.cookie).await).contains(&id));
    assert!(!ids(fx.world.get("/v1/portal/notices", &fx.balas.cookie).await).contains(&id));
    assert_eq!(
        portal_confirm(fx, &fx.balas, &id).await.status,
        StatusCode::NOT_FOUND
    );
    let read = fx
        .world
        .post(
            "/v1/portal/notices/read",
            &fx.balas.cookie,
            &json!({"ids": [id]}),
        )
        .await;
    assert_eq!(read.status, StatusCode::NO_CONTENT);
    assert_eq!(
        receipts(fx, &id).await,
        0,
        "reading what is not addressed to them is ignored"
    );
}

async fn drafts_staff_notices_and_ended_notices_are_not_for_parents(fx: &Fx) {
    let draft = write(
        fx,
        &fx.author,
        json!({"audience": "guardians", "publish": false}),
    )
    .await;
    let staff_only = write(fx, &fx.author, json!({"audience": "staff"})).await;
    let ended = write(fx, &fx.author, json!({"audience": "guardians"})).await;
    sqlx::query("update notice set expires_on = '2020-01-01' where id = $1")
        .bind(&ended)
        .execute(&fx.world.owner)
        .await
        .unwrap();
    for hidden in [&draft, &staff_only, &ended] {
        assert_eq!(
            portal_confirm(fx, &fx.mother, hidden).await.status,
            StatusCode::NOT_FOUND,
            "{hidden}"
        );
    }
    let team = fx
        .world
        .post(
            &format!("/v1/notices/{draft}/acknowledge"),
            &fx.other.cookie,
            &json!({}),
        )
        .await;
    assert_eq!(team.status, StatusCode::NOT_FOUND);
    // A parent never reaches a staff route.
    let reply = fx
        .world
        .post(
            &format!("/v1/notices/{staff_only}/read"),
            &fx.mother.cookie,
            &json!({}),
        )
        .await;
    assert_eq!(reply.status, StatusCode::FORBIDDEN);
}

/// Another institution's notice is not found, by every route, with and without row-level security.
async fn another_institution_finds_nothing(fx: &Fx) {
    let id = write(fx, &fx.author, json!({"audience": "all"})).await;
    for world in [&fx.world, &fx.world.without_rls()] {
        async fn by(world: &support::World, method: &str, path: String, who: &Person) -> Reply {
            kit::send(
                world,
                method,
                &path,
                &who.cookie,
                &json!({"title": "Hijacked"}),
            )
            .await
        }
        for (method, path) in [
            ("GET", format!("/v1/notices/{id}")),
            ("PATCH", format!("/v1/notices/{id}")),
            ("DELETE", format!("/v1/notices/{id}")),
            ("POST", format!("/v1/notices/{id}/publish")),
            ("POST", format!("/v1/notices/{id}/unpublish")),
            ("GET", format!("/v1/notices/{id}/reach")),
            ("POST", format!("/v1/notices/{id}/remind")),
            ("POST", format!("/v1/notices/{id}/read")),
            ("POST", format!("/v1/notices/{id}/acknowledge")),
        ] {
            let reply = by(world, method, path.clone(), &fx.owner_b).await;
            assert_eq!(
                reply.status,
                StatusCode::NOT_FOUND,
                "{method} {path}: {}",
                reply.body
            );
        }
        assert_eq!(
            by(
                world,
                "POST",
                format!("/v1/portal/notices/{id}/acknowledge"),
                &fx.mother_b
            )
            .await
            .status,
            StatusCode::NOT_FOUND
        );
        let list = world.get("/v1/notices", &fx.owner_b.cookie).await;
        assert_eq!(list.body["total"], json!(0));
    }
    assert_eq!(
        notice(fx, &fx.author, &id).await["title"],
        json!("Sports day moves"),
        "nothing changed"
    );
}

async fn the_portal_tells_a_parent_whether_they_confirmed(fx: &Fx) {
    let id = write(
        fx,
        &fx.author,
        json!({"audience": "guardians", "title": "Portal flags"}),
    )
    .await;
    let mine = |parent: &Person| {
        let cookie = parent.cookie.clone();
        let id = id.clone();
        async move {
            let reply = fx.world.get("/v1/portal/notices", &cookie).await;
            reply.body["notices"]
                .as_array()
                .unwrap()
                .iter()
                .find(|n| n["id"] == json!(id))
                .unwrap()
                .clone()
        }
    };
    let before = mine(&fx.mother).await;
    assert_eq!(
        (
            before["requireAcknowledgement"].clone(),
            before["acknowledged"].clone(),
            before["acknowledgedEarlier"].clone()
        ),
        (json!(true), json!(false), json!(false))
    );
    assert_eq!(before["postedBy"], json!("Person author"));
    portal_confirm(fx, &fx.mother, &id).await;
    assert_eq!(mine(&fx.mother).await["acknowledged"], json!(true));
    assert_eq!(mine(&fx.father).await["acknowledged"], json!(false));
}

/// New words ask again; anything else does not; a draft's words are not counted.
async fn confirming_is_for_particular_words(fx: &Fx) {
    let id = write(
        fx,
        &fx.author,
        json!({"audience": "guardians", "title": "Revision"}),
    )
    .await;
    portal_confirm(fx, &fx.mother, &id).await;
    let edited = fx
        .world
        .patch(
            &format!("/v1/notices/{id}"),
            &fx.author.cookie,
            &json!({"body": "Sports day is now on Saturday."}),
        )
        .await;
    assert_eq!(
        edited.body["notice"]["revision"],
        json!(2),
        "{}",
        edited.body
    );
    let seen = fx.world.get("/v1/portal/notices", &fx.mother.cookie).await;
    let mine = seen.body["notices"]
        .as_array()
        .unwrap()
        .iter()
        .find(|n| n["id"] == json!(id))
        .unwrap()
        .clone();
    assert_eq!(
        (
            mine["acknowledged"].clone(),
            mine["acknowledgedEarlier"].clone()
        ),
        (json!(false), json!(true))
    );
    let who = reach(fx, &fx.author, &id, "").await;
    assert_eq!(who.body["families"]["acknowledged"], json!(0));
    let state = |reply: &Reply, user: &str| {
        reply.body["people"]
            .as_array()
            .unwrap()
            .iter()
            .find(|p| p["userId"] == json!(user))
            .unwrap()["state"]
            .clone()
    };
    assert_eq!(state(&who, &fx.mother.user), json!("earlier"));
    portal_confirm(fx, &fx.mother, &id).await;
    let again = fx.world.get("/v1/portal/notices", &fx.mother.cookie).await;
    assert_eq!(
        again.body["notices"]
            .as_array()
            .unwrap()
            .iter()
            .find(|n| n["id"] == json!(id))
            .unwrap()["acknowledged"],
        json!(true)
    );

    let kept = write(
        fx,
        &fx.author,
        json!({"audience": "guardians", "title": "Kept"}),
    )
    .await;
    portal_confirm(fx, &fx.mother, &kept).await;
    for change in [
        json!({"pinned": true}),
        json!({"body": "Sports day is now on Friday."}),
        json!({"title": "Kept"}),
    ] {
        fx.world
            .patch(&format!("/v1/notices/{kept}"), &fx.author.cookie, &change)
            .await;
    }
    assert_eq!(notice(fx, &fx.author, &kept).await["revision"], json!(1));

    let draft = write(
        fx,
        &fx.author,
        json!({"audience": "guardians", "publish": false}),
    )
    .await;
    let edited = fx
        .world
        .patch(
            &format!("/v1/notices/{draft}"),
            &fx.author.cookie,
            &json!({"body": "Different words."}),
        )
        .await;
    assert_eq!(
        edited.body["notice"]["revision"],
        json!(1),
        "editing a draft is not changing words people read"
    );
}

async fn the_author_sees_everyone_and_where_they_stand(fx: &Fx) {
    let id = write(fx, &fx.author, json!({"audience": "all", "title": "Reach"})).await;
    fx.world
        .post(
            "/v1/portal/notices/read",
            &fx.mother.cookie,
            &json!({"ids": [id]}),
        )
        .await;
    portal_confirm(fx, &fx.father, &id).await;
    fx.world
        .post(
            &format!("/v1/notices/{id}/read"),
            &fx.other.cookie,
            &json!({}),
        )
        .await;
    let who = reach(fx, &fx.author, &id, "").await;
    assert_eq!(who.status, StatusCode::OK, "{}", who.body);
    assert_eq!(who.body["requireAcknowledgement"], json!(true));
    assert_eq!(
        who.body["withoutAccount"],
        json!(1),
        "the aunt has an address and no account"
    );
    assert_eq!(
        who.body["families"],
        json!({"target": 3, "read": 2, "acknowledged": 1})
    );
    assert_eq!(
        who.body["staff"],
        json!({"target": 8, "read": 1, "acknowledged": 0})
    );
    let stand: std::collections::HashMap<String, String> = who.body["people"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| {
            (
                p["userId"].as_str().unwrap().to_owned(),
                p["state"].as_str().unwrap().to_owned(),
            )
        })
        .collect();
    assert_eq!(stand[&fx.mother.user], "read");
    assert_eq!(stand[&fx.father.user], "acknowledged");
    assert_eq!(stand[&fx.other.user], "read");
    assert_eq!(stand[&fx.accountant.user], "waiting");
    assert_eq!(
        reach(fx, &fx.admin, &id, "").await.body["total"],
        who.body["total"],
        "an administrator sees the same"
    );
    assert_eq!(
        notice(fx, &fx.author, &id).await["reach"],
        json!(12),
        "8 on the team and 4 guardians of current students"
    );
}

async fn the_list_of_readers_puts_those_who_have_not_acted_first(fx: &Fx) {
    let id = write(
        fx,
        &fx.author,
        json!({"audience": "guardians", "title": "Filter"}),
    )
    .await;
    portal_confirm(fx, &fx.father, &id).await;
    let all = reach(fx, &fx.author, &id, "").await;
    let states: Vec<&str> = all.body["people"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| p["state"].as_str().unwrap())
        .collect();
    assert_eq!(states, ["waiting", "waiting", "acknowledged"]);
    let waiting = reach(fx, &fx.author, &id, "?state=waiting").await;
    assert_eq!(waiting.body["people"].as_array().unwrap().len(), 2);
    let named = reach(fx, &fx.author, &id, "?q=FATHER").await;
    assert_eq!(named.body["total"], json!(1));
    assert_eq!(named.body["people"][0]["userId"], json!(fx.father.user));
    let paged = reach(fx, &fx.author, &id, "?limit=1&offset=1").await;
    assert_eq!(
        (
            paged.body["people"].as_array().unwrap().len(),
            paged.body["total"].clone()
        ),
        (1, json!(3))
    );
    let bad = reach(fx, &fx.author, &id, "?state=gone").await;
    assert_eq!(
        (bad.status, bad.code()),
        (StatusCode::BAD_REQUEST, "validation")
    );
    // A blank filter is no filter.
    assert_eq!(
        reach(fx, &fx.author, &id, "?state=&q=").await.body["total"],
        json!(3)
    );
}

async fn only_the_author_and_administrators_see_who_has_read_it(fx: &Fx) {
    let id = write(fx, &fx.author, json!({"title": "Private"})).await;
    for (who, why) in [(&fx.other, "a teacher"), (&fx.accountant, "an accountant")] {
        let reply = reach(fx, who, &id, "").await;
        assert_eq!(reply.status, StatusCode::FORBIDDEN, "{why}");
    }
    let reply = fx
        .world
        .post(
            &format!("/v1/notices/{id}/remind"),
            &fx.other.cookie,
            &json!({}),
        )
        .await;
    assert_eq!(reply.status, StatusCode::FORBIDDEN);
    let draft = write(fx, &fx.author, json!({"publish": false})).await;
    assert_eq!(
        reach(fx, &fx.other, &draft, "").await.status,
        StatusCode::NOT_FOUND,
        "someone else's draft does not exist for them"
    );
    assert_eq!(
        reach(fx, &fx.gate, &id, "").await.status,
        StatusCode::FORBIDDEN
    );
}

async fn someone_who_stopped_being_addressed_stays_on_the_record(fx: &Fx) {
    let id = write(
        fx,
        &fx.author,
        json!({"audience": "guardians", "classIds": [fx.class_b]}),
    )
    .await;
    portal_confirm(fx, &fx.balas, &id).await;
    sqlx::query("update student set status = 'former' where id = $1")
        .bind(&fx.bala)
        .execute(&fx.world.owner)
        .await
        .unwrap();
    let who = reach(fx, &fx.author, &id, "").await;
    assert_eq!(who.body["families"]["target"], json!(0));
    assert_eq!(
        who.body["people"],
        json!([{"userId": fx.balas.user, "name": "Person balas", "kind": "family", "state": "acknowledged",
        "readAt": who.body["people"][0]["readAt"], "acknowledgedAt": who.body["people"][0]["acknowledgedAt"]}])
    );
    sqlx::query("update student set status = 'active' where id = $1")
        .bind(&fx.bala)
        .execute(&fx.world.owner)
        .await
        .unwrap();
}

async fn reading_never_moves_the_first_time(fx: &Fx) {
    let id = write(
        fx,
        &fx.author,
        json!({"audience": "guardians", "requireAcknowledgement": false}),
    )
    .await;
    let read = |extra: Value| {
        post_as(
            fx,
            "/v1/portal/notices/read",
            &fx.mother,
            json!({"ids": [id, extra]}),
        )
    };
    assert_eq!(read(json!(uuid(9, 9))).await.status, StatusCode::NO_CONTENT);
    let first: String = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
        "select read_at::text from notice_receipt where notice_id = '{id}'"
    )))
    .fetch_one(&fx.world.owner)
    .await
    .unwrap();
    assert_eq!(read(json!(uuid(9, 8))).await.status, StatusCode::NO_CONTENT);
    let after: String = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
        "select read_at::text from notice_receipt where notice_id = '{id}'"
    )))
    .fetch_one(&fx.world.owner)
    .await
    .unwrap();
    assert_eq!((receipts(fx, &id).await, after), (1, first));
    let who = reach(fx, &fx.author, &id, "").await;
    assert_eq!(
        (
            who.body["families"]["read"].clone(),
            who.body["families"]["acknowledged"].clone()
        ),
        (json!(1), json!(0))
    );
    let bad = fx
        .world
        .post(
            "/v1/portal/notices/read",
            &fx.mother.cookie,
            &json!({"ids": ["nope"]}),
        )
        .await;
    assert_eq!(
        (bad.status, detail(&bad)),
        (StatusCode::BAD_REQUEST, "each value in ids must be a UUID")
    );
    let staff = fx
        .world
        .post(
            &format!("/v1/notices/{id}/read"),
            &fx.other.cookie,
            &json!({}),
        )
        .await;
    assert_eq!(staff.status, StatusCode::NO_CONTENT);
    assert_eq!(
        receipts(fx, &id).await,
        1,
        "a notice for guardians is not addressed to the team: nothing noted"
    );
}

/// Nothing is mailed: the reminder is one outbox row naming who is still to confirm.
async fn reminding_queues_one_event_for_those_who_have_not_confirmed(fx: &Fx) {
    let id = write(fx, &fx.author, json!({"audience": "guardians", "title": "Remind me", "body": "Secret-words about the trip."})).await;
    portal_confirm(fx, &fx.father, &id).await;
    let reply = fx
        .world
        .post(
            &format!("/v1/notices/{id}/remind"),
            &fx.author.cookie,
            &json!({}),
        )
        .await;
    assert_eq!(
        (reply.status, reply.body.clone()),
        (StatusCode::OK, json!({"sent": 2, "failed": 0}))
    );
    let events: Vec<(String, Value)> = sqlx::query_as("select topic, payload from outbox_event where aggregate_id = $1 and topic = 'notice.reminded'")
        .bind(&id).fetch_all(&fx.world.owner).await.unwrap();
    assert_eq!(events.len(), 1);
    let mut users: Vec<String> = events[0].1["recipients"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r["userId"].as_str().unwrap().to_owned())
        .collect();
    users.sort();
    assert_eq!(users, [fx.balas.user.clone(), fx.mother.user.clone()]);
    assert!(
        !events[0].1.to_string().contains("Secret-words"),
        "the words stay behind the sign-in"
    );
    assert!(reach(fx, &fx.author, &id, "").await.body["remindedAt"].is_string());

    let again = fx
        .world
        .post(
            &format!("/v1/notices/{id}/remind"),
            &fx.author.cookie,
            &json!({}),
        )
        .await;
    assert_eq!(
        (again.status, again.code()),
        (StatusCode::CONFLICT, "reminded-today")
    );
    assert_eq!(
        detail(&again),
        "Everyone was reminded in the last day. Try again tomorrow."
    );
    sqlx::query("update notice set reminded_at = now() at time zone 'utc' - interval '25 hours' where id = $1").bind(&id).execute(&fx.world.owner).await.unwrap();
    let later = fx
        .world
        .post(
            &format!("/v1/notices/{id}/remind"),
            &fx.author.cookie,
            &json!({}),
        )
        .await;
    assert_eq!(later.body["sent"], json!(2), "{}", later.body);
}

async fn reminding_the_team_names_everyone_on_it(fx: &Fx) {
    let id = write(
        fx,
        &fx.author,
        json!({"audience": "staff", "title": "Team"}),
    )
    .await;
    let reply = fx
        .world
        .post(
            &format!("/v1/notices/{id}/remind"),
            &fx.author.cookie,
            &json!({}),
        )
        .await;
    assert_eq!(reply.body["sent"], json!(8), "{}", reply.body);
    let topic: String = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
        "select topic from outbox_event where aggregate_id = '{id}'"
    )))
    .fetch_one(&fx.world.owner)
    .await
    .unwrap();
    assert_eq!(topic, "notice.reminded");
}

async fn there_is_nobody_to_remind_once_everyone_confirmed(fx: &Fx) {
    let id = write(
        fx,
        &fx.author,
        json!({"audience": "guardians", "title": "Done"}),
    )
    .await;
    for parent in [&fx.mother, &fx.father, &fx.balas] {
        portal_confirm(fx, parent, &id).await;
    }
    let all = fx
        .world
        .post(
            &format!("/v1/notices/{id}/remind"),
            &fx.author.cookie,
            &json!({}),
        )
        .await;
    assert_eq!(
        (all.status, detail(&all)),
        (StatusCode::CONFLICT, "Everyone has confirmed it.")
    );
    let plain = write(
        fx,
        &fx.author,
        json!({"audience": "guardians", "requireAcknowledgement": false}),
    )
    .await;
    let reply = fx
        .world
        .post(
            &format!("/v1/notices/{plain}/remind"),
            &fx.author.cookie,
            &json!({}),
        )
        .await;
    assert_eq!(detail(&reply), "It does not ask anyone to confirm it.");
    let draft = write(fx, &fx.author, json!({"publish": false})).await;
    let reply = fx
        .world
        .post(
            &format!("/v1/notices/{draft}/remind"),
            &fx.author.cookie,
            &json!({}),
        )
        .await;
    assert_eq!(
        (reply.status, detail(&reply)),
        (StatusCode::CONFLICT, "Publish it first.")
    );
    let none: i64 = fx
        .world
        .count(&format!(
            "select count(*) from outbox_event where aggregate_id in ('{id}', '{plain}', '{draft}')"
        ))
        .await;
    assert_eq!(none, 0);
}

/// Two reminders at once send one.
async fn two_reminders_at_once_queue_one(fx: &Fx) {
    let id = write(
        fx,
        &fx.author,
        json!({"audience": "guardians", "title": "Race"}),
    )
    .await;
    slow_inserts(&fx.world, "outbox_event", 0.3).await;
    let path = format!("/v1/notices/{id}/remind");
    let replies = join_all(3, |_| post_as(fx, &path, &fx.author, json!({}))).await;
    calm(&fx.world, "outbox_event").await;
    let ok = replies
        .iter()
        .filter(|r| r.status == StatusCode::OK)
        .count();
    let conflicts = replies
        .iter()
        .filter(|r| r.status == StatusCode::CONFLICT)
        .count();
    assert_eq!(
        (ok, conflicts),
        (1, 2),
        "{:?}",
        replies.iter().map(|r| r.status).collect::<Vec<_>>()
    );
    assert_eq!(
        fx.world
            .count(&format!(
                "select count(*) from outbox_event where aggregate_id = '{id}'"
            ))
            .await,
        1
    );
}

async fn writing_a_notice_says_what_is_missing(fx: &Fx) {
    let post = |body: Value| post_as(fx, "/v1/notices", &fx.author, body);
    let said = |reply: Reply| (reply.status, detail(&reply).to_owned());
    assert_eq!(
        said(post(json!({"body": "x"})).await),
        (StatusCode::BAD_REQUEST, "Give the {notice} a title.".into())
    );
    assert_eq!(
        said(post(json!({"title": "  "})).await),
        (StatusCode::BAD_REQUEST, "Give the {notice} a title.".into())
    );
    assert_eq!(
        said(post(json!({"title": "T", "publish": true})).await),
        (
            StatusCode::BAD_REQUEST,
            "Write the message before publishing it.".into()
        )
    );
    assert_eq!(
        said(post(json!({"title": "T", "audience": "everyone"})).await),
        (
            StatusCode::BAD_REQUEST,
            "Choose who the {notice} is for.".into()
        )
    );
    assert_eq!(
        said(post(json!({"title": "T", "expiresOn": "2026-02-30"})).await),
        (
            StatusCode::BAD_REQUEST,
            "Choose a real date to end on.".into()
        )
    );
    assert_eq!(
        said(post(json!({"title": "T", "expiresOn": "2020-01-01"})).await),
        (
            StatusCode::BAD_REQUEST,
            "Choose today or a later day to end on.".into()
        )
    );
    assert_eq!(
        said(post(json!({"title": "T", "classIds": [uuid(7, 7)]})).await),
        (
            StatusCode::NOT_FOUND,
            "One of those {group.many} was not found.".into()
        )
    );
    let elsewhere = fx
        .world
        .post(
            "/v1/notices",
            &fx.author.cookie,
            &json!({"title": "T", "classIds": [uuid(1, 3)]}),
        )
        .await;
    assert_eq!(
        elsewhere.status,
        StatusCode::NOT_FOUND,
        "another institution's class is not found"
    );
    assert_eq!(
        said(post(json!({"title": "T", "pinned": null})).await),
        (StatusCode::BAD_REQUEST, "Say whether to pin it.".into())
    );
    assert_eq!(
        said(post(json!({"title": 5})).await).0,
        StatusCode::BAD_REQUEST
    );
    let draft = post(json!({"title": "  Tidy   title  ", "body": "One   \n\n\n\nTwo  ", "classIds": [fx.class_a, fx.class_a], "audience": "guardians", "pinned": true, "expiresOn": "2099-01-01"})).await;
    assert_eq!(draft.status, StatusCode::CREATED, "{}", draft.body);
    let n = &draft.body["notice"];
    assert_eq!(
        (
            n["status"].clone(),
            n["body"].clone(),
            n["pinned"].clone(),
            n["expiresOn"].clone()
        ),
        (
            json!("draft"),
            json!("One\n\nTwo"),
            json!(true),
            json!("2099-01-01")
        )
    );
    assert_eq!(n["classes"], json!([{"id": fx.class_a, "name": "Class A"}]));
    assert_eq!(
        (
            n["allClasses"].clone(),
            n["publishedAt"].clone(),
            n["canManage"].clone()
        ),
        (json!(false), Value::Null, json!(true))
    );
}

async fn changing_a_notice_is_for_its_author_and_administrators(fx: &Fx) {
    let id = write(
        fx,
        &fx.author,
        json!({"audience": "guardians", "classIds": [fx.class_a], "title": "Mine"}),
    )
    .await;
    let denied = patch_notice(fx, &id, &fx.other, json!({"title": "Taken"})).await;
    assert_eq!(
        (denied.status, detail(&denied)),
        (
            StatusCode::FORBIDDEN,
            "Only its author or an administrator can change this {notice}."
        )
    );
    assert_eq!(
        fx.world
            .delete(&format!("/v1/notices/{id}"), &fx.other.cookie)
            .await
            .status,
        StatusCode::FORBIDDEN
    );
    assert_eq!(
        patch_notice(fx, &id, &fx.admin, json!({"title": "Edited by admin"}))
            .await
            .status,
        StatusCode::OK
    );
    let empty = patch_notice(fx, &id, &fx.author, json!({"title": ""})).await;
    assert_eq!(detail(&empty), "The {notice} needs a title.");
    let blank = patch_notice(fx, &id, &fx.author, json!({"body": ""})).await;
    assert_eq!(detail(&blank), "A published {notice} needs its message.");
    // Audience and classes: every class, then back to one, then the team alone drops the classes.
    let all = patch_notice(fx, &id, &fx.author, json!({"classIds": null})).await;
    assert_eq!(
        (
            all.body["notice"]["allClasses"].clone(),
            all.body["notice"]["classes"].clone()
        ),
        (json!(true), json!([]))
    );
    let one = patch_notice(fx, &id, &fx.author, json!({"classIds": [fx.class_b]})).await;
    assert_eq!(
        one.body["notice"]["classes"],
        json!([{"id": fx.class_b, "name": "Class B"}])
    );
    let kept = patch_notice(fx, &id, &fx.author, json!({"audience": "all"})).await;
    assert_eq!(
        kept.body["notice"]["classes"].as_array().unwrap().len(),
        1,
        "changing only the audience keeps the classes"
    );
    let team = patch_notice(fx, &id, &fx.author, json!({"audience": "staff"})).await;
    assert_eq!(
        (
            team.body["notice"]["allClasses"].clone(),
            team.body["notice"]["classes"].clone()
        ),
        (json!(true), json!([]))
    );
    let ended = patch_notice(fx, &id, &fx.author, json!({"expiresOn": "2020-01-01"})).await;
    assert_eq!(ended.status, StatusCode::BAD_REQUEST);
    sqlx::query("update notice set expires_on = '2020-01-01' where id = $1")
        .bind(&id)
        .execute(&fx.world.owner)
        .await
        .unwrap();
    assert_eq!(
        patch_notice(
            fx,
            &id,
            &fx.author,
            json!({"expiresOn": "2020-01-01", "pinned": true})
        )
        .await
        .status,
        StatusCode::OK,
        "an end day already past may stay"
    );
    assert_eq!(
        patch_notice(fx, &id, &fx.author, json!({"expiresOn": ""}))
            .await
            .body["notice"]["expiresOn"],
        Value::Null
    );
    let gone = fx
        .world
        .delete(&format!("/v1/notices/{id}"), &fx.author.cookie)
        .await;
    assert_eq!(
        (gone.status, gone.body),
        (StatusCode::OK, json!({"status": "ok"}))
    );
    assert_eq!(
        fx.world
            .get(&format!("/v1/notices/{id}"), &fx.author.cookie)
            .await
            .status,
        StatusCode::NOT_FOUND
    );
}

async fn publishing_announces_once_and_unpublishing_returns_to_a_draft(fx: &Fx) {
    let id = write(
        fx,
        &fx.author,
        json!({"publish": false, "title": "Announce"}),
    )
    .await;
    let published = fx
        .world
        .post(
            &format!("/v1/notices/{id}/publish"),
            &fx.author.cookie,
            &json!({}),
        )
        .await;
    assert_eq!(
        (published.status, published.body["notice"]["status"].clone()),
        (StatusCode::OK, json!("published"))
    );
    assert!(
        published.body["notice"]["publishedAt"].is_string()
            && published.body["notice"]["publishedOn"].is_string()
    );
    fx.world
        .post(
            &format!("/v1/notices/{id}/publish"),
            &fx.author.cookie,
            &json!({}),
        )
        .await;
    let events: Vec<Value> = sqlx::query_scalar(
        "select payload from outbox_event where aggregate_id = $1 and topic = 'notice.published'",
    )
    .bind(&id)
    .fetch_all(&fx.world.owner)
    .await
    .unwrap();
    assert_eq!(
        events,
        [json!({"noticeId": id, "title": "Announce"})],
        "publishing a published notice changes nothing"
    );
    let back = fx
        .world
        .post(
            &format!("/v1/notices/{id}/unpublish"),
            &fx.author.cookie,
            &json!({}),
        )
        .await;
    assert_eq!(
        (
            back.body["notice"]["status"].clone(),
            back.body["notice"]["publishedAt"].clone()
        ),
        (json!("draft"), Value::Null)
    );
    let empty = fx
        .world
        .post(
            "/v1/notices",
            &fx.author.cookie,
            &json!({"title": "No words"}),
        )
        .await;
    let empty_id = empty.body["notice"]["id"].as_str().unwrap().to_owned();
    let refused = fx
        .world
        .post(
            &format!("/v1/notices/{empty_id}/publish"),
            &fx.author.cookie,
            &json!({}),
        )
        .await;
    assert_eq!(detail(&refused), "Write the message before publishing it.");
    let other = fx
        .world
        .post(
            &format!("/v1/notices/{id}/publish"),
            &fx.other.cookie,
            &json!({}),
        )
        .await;
    assert_eq!(
        other.status,
        StatusCode::NOT_FOUND,
        "a draft that is not theirs does not exist for them"
    );
    // Writing a notice already published announces nothing: the legacy only announced on publish.
    let at_once = write(fx, &fx.author, json!({"title": "At once"})).await;
    assert_eq!(
        fx.world
            .count(&format!(
                "select count(*) from outbox_event where aggregate_id = '{at_once}'"
            ))
            .await,
        0
    );
}

async fn the_list_is_searched_filtered_and_paged(fx: &Fx) {
    let a = write(
        fx,
        &fx.author,
        json!({"title": "Zebra list", "audience": "staff", "pinned": true}),
    )
    .await;
    let b = write(
        fx,
        &fx.author,
        json!({"title": "Yak list", "audience": "guardians"}),
    )
    .await;
    let draft = write(
        fx,
        &fx.author,
        json!({"title": "Xerus list", "publish": false}),
    )
    .await;
    let list = |who: &Person, query: &str| {
        let cookie = who.cookie.clone();
        let query = query.to_owned();
        async move {
            let reply = fx.world.get(&format!("/v1/notices?{query}"), &cookie).await;
            assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
            let ids: Vec<String> = reply.body["notices"]
                .as_array()
                .unwrap()
                .iter()
                .map(|n| n["id"].as_str().unwrap().to_owned())
                .collect();
            (ids, reply.body["total"].as_i64().unwrap())
        }
    };
    let (ids, _) = list(&fx.author, "q=list").await;
    assert!([&a, &draft, &b].iter().all(|id| ids.contains(id)));
    assert_eq!(ids.first(), Some(&a), "pinned first");
    let (others, total) = list(&fx.other, "q=list").await;
    assert!(
        !others.contains(&draft) && total == 2,
        "a draft is for its author and administrators"
    );
    assert!(list(&fx.admin, "q=list").await.0.contains(&draft));
    assert_eq!(
        list(&fx.author, "q=list&status=draft").await.0,
        [draft.clone()]
    );
    assert_eq!(
        list(&fx.author, "q=list&audience=staff").await.0,
        [a.clone()]
    );
    assert_eq!(list(&fx.author, "q=LIST&sort=oldest&limit=1").await.1, 3);
    assert_eq!(
        list(&fx.author, "q=list&sort=oldest").await.0.first(),
        Some(&a),
        "oldest first when asked"
    );
    assert_eq!(list(&fx.author, "q=list&limit=2&offset=2").await.0.len(), 1);
    assert_eq!(
        list(&fx.author, "q=%25").await.1,
        0,
        "a percent sign is text, not a wildcard"
    );
    let bad = fx.world.get("/v1/notices?limit=0", &fx.author.cookie).await;
    assert_eq!(bad.status, StatusCode::BAD_REQUEST);
    sqlx::query("update notice set expires_on = '2020-01-01' where id = $1")
        .bind(&b)
        .execute(&fx.world.owner)
        .await
        .unwrap();
    assert_eq!(
        list(&fx.author, "q=list&status=expired").await.0,
        [b.clone()]
    );
    assert_eq!(list(&fx.author, "q=list&status=published").await.0, [a]);
}

async fn the_roles_decide_who_may_do_what(fx: &Fx) {
    let id = write(fx, &fx.author, json!({"title": "Roles"})).await;
    let status = |reply: Reply| reply.status;
    assert_eq!(
        status(fx.world.get("/v1/notices", &fx.reader.cookie).await),
        StatusCode::OK
    );
    assert_eq!(
        status(
            fx.world
                .get(&format!("/v1/notices/{id}"), &fx.reader.cookie)
                .await
        ),
        StatusCode::OK
    );
    assert_eq!(
        status(
            fx.world
                .post("/v1/notices", &fx.reader.cookie, &json!({"title": "x"}))
                .await
        ),
        StatusCode::FORBIDDEN
    );
    assert_eq!(
        status(fx.world.get("/v1/notices", &fx.gate.cookie).await),
        StatusCode::FORBIDDEN
    );
    assert_eq!(
        status(fx.world.call("GET", "/v1/notices", None, &[], None).await),
        StatusCode::UNAUTHORIZED
    );
    assert_eq!(
        status(fx.world.get("/v1/notices", &fx.mother.cookie).await),
        StatusCode::FORBIDDEN,
        "a parent has no staff permission"
    );
    // Any member of the team opens and confirms notices addressed to it, whatever they may edit.
    let team = write(
        fx,
        &fx.author,
        json!({"audience": "staff", "title": "For all"}),
    )
    .await;
    for who in [&fx.reader, &fx.gate] {
        let read = fx
            .world
            .post(&format!("/v1/notices/{team}/read"), &who.cookie, &json!({}))
            .await;
        assert_eq!(read.status, StatusCode::NO_CONTENT, "{}", who.user);
        let confirm = fx
            .world
            .post(
                &format!("/v1/notices/{team}/acknowledge"),
                &who.cookie,
                &json!({}),
            )
            .await;
        // A member without `communication.view` confirms, but cannot read the notice back to see it.
        assert!(
            matches!(confirm.status, StatusCode::OK | StatusCode::NOT_FOUND),
            "{:?}",
            confirm.status
        );
    }
    assert_eq!(
        status(
            fx.world
                .post(
                    &format!("/v1/portal/notices/{id}/acknowledge"),
                    &fx.author.cookie,
                    &json!({})
                )
                .await
        ),
        StatusCode::FORBIDDEN,
        "staff are not parents"
    );
    assert_eq!(
        status(
            fx.world
                .get("/v1/notices/not-an-id", &fx.author.cookie)
                .await
        ),
        StatusCode::NOT_FOUND
    );
}

/// A failure on the last write undoes the whole request: no notice, no classes, no event.
async fn a_failure_undoes_the_whole_request(fx: &Fx) {
    fail_inserts(&fx.world, "notice_class").await;
    let before = fx.world.count("select count(*) from notice").await;
    let reply = fx
        .world
        .post(
            "/v1/notices",
            &fx.author.cookie,
            &json!({"title": "Doomed", "audience": "guardians", "classIds": [fx.class_a]}),
        )
        .await;
    calm(&fx.world, "notice_class").await;
    assert_eq!(reply.status, StatusCode::INTERNAL_SERVER_ERROR);
    assert_eq!(
        fx.world.count("select count(*) from notice").await,
        before,
        "no notice was kept"
    );
    let id = write(
        fx,
        &fx.author,
        json!({"publish": false, "title": "Draft stays"}),
    )
    .await;
    fail_inserts(&fx.world, "outbox_event").await;
    let failed = fx
        .world
        .post(
            &format!("/v1/notices/{id}/publish"),
            &fx.author.cookie,
            &json!({}),
        )
        .await;
    calm(&fx.world, "outbox_event").await;
    assert_eq!(failed.status, StatusCode::INTERNAL_SERVER_ERROR);
    assert_eq!(
        notice(fx, &fx.author, &id).await["status"],
        json!("draft"),
        "published_at was rolled back with the event"
    );
    let remind = write(
        fx,
        &fx.author,
        json!({"audience": "guardians", "title": "Remind fails"}),
    )
    .await;
    fail_inserts(&fx.world, "outbox_event").await;
    let failed = fx
        .world
        .post(
            &format!("/v1/notices/{remind}/remind"),
            &fx.author.cookie,
            &json!({}),
        )
        .await;
    calm(&fx.world, "outbox_event").await;
    assert_eq!(failed.status, StatusCode::INTERNAL_SERVER_ERROR);
    let reminded: Option<String> =
        sqlx::query_scalar("select reminded_at::text from notice where id = $1")
            .bind(&remind)
            .fetch_one(&fx.world.owner)
            .await
            .unwrap();
    assert_eq!(reminded, None, "the once-a-day clock was not started");
}

#[tokio::test]
async fn notices_end_to_end() {
    let server = TempPostgres::start().await.unwrap();
    let fx = kit::school(&server).await;
    a_notice_for_the_team_asks_until_confirmed(&fx).await;
    a_notice_for_guardians_does_not_ask_the_team(&fx).await;
    confirming_is_once_and_safe_to_repeat(&fx).await;
    a_notice_that_does_not_ask_cannot_be_confirmed(&fx).await;
    a_notice_reaches_only_the_classes_it_names(&fx).await;
    drafts_staff_notices_and_ended_notices_are_not_for_parents(&fx).await;
    another_institution_finds_nothing(&fx).await;
    the_portal_tells_a_parent_whether_they_confirmed(&fx).await;
    confirming_is_for_particular_words(&fx).await;
    the_author_sees_everyone_and_where_they_stand(&fx).await;
    the_list_of_readers_puts_those_who_have_not_acted_first(&fx).await;
    only_the_author_and_administrators_see_who_has_read_it(&fx).await;
    someone_who_stopped_being_addressed_stays_on_the_record(&fx).await;
    reading_never_moves_the_first_time(&fx).await;
    reminding_queues_one_event_for_those_who_have_not_confirmed(&fx).await;
    reminding_the_team_names_everyone_on_it(&fx).await;
    there_is_nobody_to_remind_once_everyone_confirmed(&fx).await;
    two_reminders_at_once_queue_one(&fx).await;
    writing_a_notice_says_what_is_missing(&fx).await;
    changing_a_notice_is_for_its_author_and_administrators(&fx).await;
    publishing_announces_once_and_unpublishing_returns_to_a_draft(&fx).await;
    the_list_is_searched_filtered_and_paged(&fx).await;
    the_roles_decide_who_may_do_what(&fx).await;
    a_failure_undoes_the_whole_request(&fx).await;
}
