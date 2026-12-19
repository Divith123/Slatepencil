//! Messages end to end: the real router and SQL on a private PostgreSQL, as the unprivileged role.
//! Each case repeats something the legacy `messages.e2e-spec.ts` promises: a message that is in the
//! portal at once and waits in the delivery log for the mailer (nothing is sent from a request), a
//! parent who reaches only their own children's conversations, who holds a conversation and who may
//! change that, replying up to the limit of a conversation, closing and finding conversations.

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
use kit::{Fx, Person, calm, fail_inserts, send, slow_inserts, uuid};
use persistence::testing::TempPostgres;
use serde_json::{Value, json};
use support::{Reply, join_all};

fn with(mut base: Value, over: Value) -> Value {
    for (key, value) in over.as_object().unwrap() {
        base[key] = value.clone();
    }
    base
}

fn detail(reply: &Reply) -> &str {
    reply.body["detail"].as_str().unwrap_or_default()
}

async fn post_as(fx: &Fx, path: &str, who: &Person, body: Value) -> Reply {
    fx.world.post(path, &who.cookie, &body).await
}

async fn get_as(fx: &Fx, path: &str, who: &Person) -> Reply {
    fx.world.get(path, &who.cookie).await
}

/// Starts a conversation about Asha as `by` and returns the conversation.
async fn start(fx: &Fx, by: &Person, over: Value) -> Value {
    let body = with(
        json!({"studentId": fx.asha, "subject": "Trip next week", "body": "Please send the form back by Friday."}),
        over,
    );
    let reply = post_as(fx, "/v1/messages", by, body).await;
    assert_eq!(reply.status, StatusCode::CREATED, "{}", reply.body);
    reply.body["conversation"].clone()
}

fn id_of(conversation: &Value) -> String {
    conversation["id"].as_str().unwrap().to_owned()
}

async fn reply_as(fx: &Fx, by: &Person, id: &str, body: Value) -> Reply {
    post_as(fx, &format!("/v1/messages/{id}/messages"), by, body).await
}

async fn staff_view(fx: &Fx, by: &Person, id: &str) -> Reply {
    get_as(fx, &format!("/v1/messages/{id}"), by).await
}

fn stages(conversation: &Value, index: usize) -> std::collections::BTreeMap<String, String> {
    conversation["messages"][index]["deliveries"]
        .as_array()
        .unwrap()
        .iter()
        .map(|d| {
            (
                format!(
                    "{}:{}",
                    d["recipientName"].as_str().unwrap(),
                    d["channel"].as_str().unwrap()
                ),
                d["stage"].as_str().unwrap().to_owned(),
            )
        })
        .collect()
}

async fn the_message_is_in_the_portal_and_the_mail_waits(fx: &Fx) {
    let c = start(fx, &fx.author, json!({})).await;
    assert_eq!(
        (
            c["subject"].clone(),
            c["status"].clone(),
            c["startedBy"].clone(),
            c["messageCount"].clone()
        ),
        (
            json!("Trip next week"),
            json!("open"),
            json!("staff"),
            json!(1)
        )
    );
    assert_eq!(c["person"]["name"], json!("Asha Rao"));
    assert_eq!(c["person"]["className"], json!("Class A"));
    assert_eq!(
        c["participants"],
        json!([{"id": fx.author.member, "name": "Person author"}])
    );
    assert_eq!(c["unread"], json!(false), "the sender has opened it");
    let stages = stages(&c, 0);
    assert_eq!(stages.len(), 4, "{stages:?}");
    for (who, channel, stage) in [
        ("mother", "app", "delivered"),
        ("father", "app", "delivered"),
        ("mother", "email", "sent"),
        ("father", "email", "sent"),
    ] {
        assert_eq!(
            stages[&format!("Person {who}:{channel}")],
            stage,
            "the mail has not been handed to a provider, so it is only sent"
        );
    }
    // The table contract the mailer polls: an email row with no `accepted_at` and no `failed_at`.
    let id = id_of(&c);
    let rows: Vec<(String, bool, bool, bool, String, String)> = sqlx::query_as(
        "select d.channel, d.sent_at is not null, d.accepted_at is null, d.failed_at is null, d.provider_id, d.failure
           from message_delivery d join conversation_message m on m.id = d.message_id
          where m.conversation_id = $1 and d.channel = 'email' order by d.recipient_name",
    )
    .bind(&id)
    .fetch_all(&fx.world.owner)
    .await
    .unwrap();
    assert_eq!(rows.len(), 2);
    for row in rows {
        assert_eq!(
            row,
            (
                "email".to_owned(),
                true,
                true,
                true,
                String::new(),
                String::new()
            )
        );
    }
    assert_eq!(
        c["messages"][0]["unreachable"],
        json!(1),
        "the aunt has an address and no account"
    );
    assert_eq!(
        c["messages"][0]["body"],
        json!("Please send the form back by Friday.")
    );
    let alone = post_as(
        fx,
        "/v1/messages",
        &fx.author,
        json!({"studentId": fx.bala, "subject": "Marks", "body": "Bala did well."}),
    )
    .await;
    assert_eq!(
        alone.body["conversation"]["messages"][0]["unreachable"],
        json!(0)
    );
    assert_eq!(
        fx.world
            .count("select count(*) from outbox_event where topic like 'message%'")
            .await,
        0,
        "the legacy announced nothing"
    );
}

async fn an_urgent_message_is_marked(fx: &Fx) {
    let c = start(
        fx,
        &fx.author,
        json!({"urgent": true, "needsAcknowledgement": true, "subject": "Urgent one"}),
    )
    .await;
    assert_eq!(
        (
            c["urgent"].clone(),
            c["messages"][0]["urgent"].clone(),
            c["messages"][0]["needsAcknowledgement"].clone()
        ),
        (json!(true), json!(true), json!(true))
    );
}

async fn a_message_must_say_something_to_a_child_who_is_there(fx: &Fx) {
    let post = |over: Value| {
        let body = with(
            json!({"studentId": fx.asha, "subject": "Topic", "body": "Words"}),
            over,
        );
        async move { post_as(fx, "/v1/messages", &fx.author, body).await }
    };
    let said = |r: Reply| (r.status, detail(&r).to_owned());
    assert_eq!(
        said(post(json!({"body": "  "})).await),
        (StatusCode::BAD_REQUEST, "Write the message.".into())
    );
    assert_eq!(
        said(post(json!({"subject": " "})).await),
        (
            StatusCode::BAD_REQUEST,
            "Give the conversation a topic.".into()
        )
    );
    assert_eq!(
        said(post(json!({"body": "x".repeat(5001)})).await),
        (
            StatusCode::BAD_REQUEST,
            "Keep the message under 5000 characters.".into()
        )
    );
    assert_eq!(
        said(post(json!({"subject": "x".repeat(121)})).await),
        (
            StatusCode::BAD_REQUEST,
            "Keep the topic under 120 characters.".into()
        )
    );
    assert_eq!(
        said(post(json!({"body": "x".repeat(10001)})).await).0,
        StatusCode::BAD_REQUEST
    );
    assert_eq!(
        said(post(json!({"studentId": uuid(8, 8)})).await),
        (StatusCode::NOT_FOUND, "That {person} was not found.".into())
    );
    assert_eq!(
        post(json!({"studentId": fx.chitra})).await.status,
        StatusCode::NOT_FOUND,
        "another institution's student"
    );
    assert_eq!(
        said(post(json!({"studentId": "nope"})).await),
        (StatusCode::BAD_REQUEST, "Choose {a person}.".into())
    );
    assert_eq!(
        fx.world
            .count("select count(*) from conversation where subject = 'Topic'")
            .await,
        0
    );
}

async fn a_parent_opens_and_confirms_in_the_portal(fx: &Fx) {
    let c = start(
        fx,
        &fx.author,
        json!({"subject": "Confirm me", "needsAcknowledgement": true}),
    )
    .await;
    let id = id_of(&c);
    let mid = c["messages"][0]["id"].as_str().unwrap().to_owned();
    let mine = get_as(fx, "/v1/portal/messages", &fx.mother).await;
    let item = mine.body["conversations"]
        .as_array()
        .unwrap()
        .iter()
        .find(|i| i["id"] == json!(id))
        .unwrap()
        .clone();
    assert_eq!(
        (
            item["unread"].clone(),
            item["toAcknowledge"].clone(),
            item["personName"].clone(),
            item["lastSide"].clone()
        ),
        (json!(true), json!(1), json!("Asha Rao"), json!("staff"))
    );
    let shown = get_as(fx, &format!("/v1/portal/messages/{id}"), &fx.mother).await;
    assert_eq!(shown.body["conversation"]["canReply"], json!(true));
    let message = &shown.body["conversation"]["messages"][0];
    assert_eq!(
        (
            message["deliveries"].clone(),
            message["unreachable"].clone(),
            message["acknowledgedAt"].clone()
        ),
        (json!([]), json!(0), Value::Null),
        "a parent never sees the delivery log or who could not be reached"
    );

    let read = post_as(
        fx,
        &format!("/v1/portal/messages/{id}/read"),
        &fx.mother,
        json!({}),
    )
    .await;
    assert_eq!(read.status, StatusCode::NO_CONTENT);
    let after = get_as(fx, "/v1/portal/messages", &fx.mother).await;
    assert_eq!(
        after.body["conversations"]
            .as_array()
            .unwrap()
            .iter()
            .find(|i| i["id"] == json!(id))
            .unwrap()["unread"],
        json!(false)
    );
    let father = get_as(fx, "/v1/portal/messages", &fx.father).await;
    assert_eq!(
        father.body["conversations"]
            .as_array()
            .unwrap()
            .iter()
            .find(|i| i["id"] == json!(id))
            .unwrap()["unread"],
        json!(true),
        "every guardian has their own reading"
    );

    let ack = format!("/v1/portal/messages/{id}/messages/{mid}/acknowledge");
    let confirmed = post_as(fx, &ack, &fx.mother, json!({})).await;
    assert_eq!(confirmed.status, StatusCode::OK, "{}", confirmed.body);
    assert!(confirmed.body["conversation"]["messages"][0]["acknowledgedAt"].is_string());
    assert_eq!(confirmed.body["conversation"]["toAcknowledge"], json!(0));
    let first: String = sqlx::query_scalar("select acknowledged_at::text from message_delivery where message_id = $1 and recipient_user_id = $2 and channel = 'app'")
        .bind(&mid).bind(&fx.mother.user).fetch_one(&fx.world.owner).await.unwrap();
    assert_eq!(
        post_as(fx, &ack, &fx.mother, json!({})).await.status,
        StatusCode::OK
    );
    let again: String = sqlx::query_scalar("select acknowledged_at::text from message_delivery where message_id = $1 and recipient_user_id = $2 and channel = 'app'")
        .bind(&mid).bind(&fx.mother.user).fetch_one(&fx.world.owner).await.unwrap();
    assert_eq!(again, first, "confirming again changes nothing");
    let father_view = get_as(fx, &format!("/v1/portal/messages/{id}"), &fx.father).await;
    assert_eq!(
        father_view.body["conversation"]["messages"][0]["acknowledgedAt"],
        Value::Null
    );
    let staff = staff_view(fx, &fx.author, &id).await;
    assert_eq!(
        stages(&staff.body["conversation"], 0)["Person mother:app"],
        "acknowledged"
    );
    assert_eq!(
        stages(&staff.body["conversation"], 0)["Person father:app"],
        "delivered"
    );

    // Not what does not ask, not what is not theirs.
    let plain = start(fx, &fx.author, json!({"subject": "Plain"})).await;
    let plain_message = plain["messages"][0]["id"].as_str().unwrap().to_owned();
    let refused = post_as(
        fx,
        &format!(
            "/v1/portal/messages/{}/messages/{plain_message}/acknowledge",
            id_of(&plain)
        ),
        &fx.mother,
        json!({}),
    )
    .await;
    assert_eq!(
        (refused.status, detail(&refused)),
        (
            StatusCode::CONFLICT,
            "That message does not ask to be confirmed."
        )
    );
    let other = post_as(
        fx,
        &format!("/v1/portal/messages/{id}/messages/{mid}/acknowledge"),
        &fx.balas,
        json!({}),
    )
    .await;
    assert_eq!(
        other.status,
        StatusCode::NOT_FOUND,
        "another family's conversation"
    );
    let unknown = post_as(
        fx,
        &format!(
            "/v1/portal/messages/{id}/messages/{}/acknowledge",
            uuid(8, 1)
        ),
        &fx.mother,
        json!({}),
    )
    .await;
    assert_eq!(
        (unknown.status, detail(&unknown)),
        (StatusCode::NOT_FOUND, "That message was not found.")
    );
    let foreign = post_as(
        fx,
        &format!(
            "/v1/portal/messages/{}/messages/{mid}/acknowledge",
            id_of(&plain)
        ),
        &fx.mother,
        json!({}),
    )
    .await;
    assert_eq!(
        foreign.status,
        StatusCode::NOT_FOUND,
        "a message of another conversation"
    );
}

async fn a_parent_reaches_only_their_own_children(fx: &Fx) {
    let c = start(fx, &fx.author, json!({"subject": "Only Asha's"})).await;
    let id = id_of(&c);
    assert_eq!(
        get_as(fx, &format!("/v1/portal/messages/{id}"), &fx.father)
            .await
            .status,
        StatusCode::OK,
        "every guardian of the child sees the same conversation"
    );
    let strange = get_as(fx, &format!("/v1/portal/messages/{id}"), &fx.balas).await;
    assert_eq!(
        (strange.status, detail(&strange)),
        (StatusCode::NOT_FOUND, "That conversation was not found.")
    );
    let listed = get_as(fx, "/v1/portal/messages", &fx.balas).await;
    assert!(
        listed.body["conversations"]
            .as_array()
            .unwrap()
            .iter()
            .all(|i| i["id"] != json!(id))
    );
    for path in [
        format!("/v1/portal/messages/{id}/read"),
        format!("/v1/portal/messages/{id}/messages"),
    ] {
        assert_eq!(
            post_as(fx, &path, &fx.balas, json!({"body": "hi"}))
                .await
                .status,
            StatusCode::NOT_FOUND,
            "{path}"
        );
    }
    let wrong_child = post_as(
        fx,
        "/v1/portal/messages",
        &fx.balas,
        json!({"childId": fx.asha, "subject": "Hi", "body": "Hello"}),
    )
    .await;
    assert_eq!(
        (wrong_child.status, detail(&wrong_child)),
        (StatusCode::NOT_FOUND, "Choose your child.")
    );
    let elsewhere = post_as(
        fx,
        "/v1/portal/messages",
        &fx.mother_b,
        json!({"childId": fx.asha, "subject": "Hi", "body": "Hello"}),
    )
    .await;
    assert_eq!(elsewhere.status, StatusCode::NOT_FOUND);
    assert_eq!(
        get_as(fx, &format!("/v1/portal/messages/{id}"), &fx.mother_b)
            .await
            .status,
        StatusCode::NOT_FOUND
    );
    let empty = post_as(
        fx,
        "/v1/portal/messages",
        &fx.balas,
        json!({"childId": fx.bala, "subject": "Hi", "body": "  "}),
    )
    .await;
    assert_eq!(detail(&empty), "Write the message.");
    let no_subject = post_as(
        fx,
        "/v1/portal/messages",
        &fx.balas,
        json!({"childId": fx.bala, "subject": "  ", "body": "x"}),
    )
    .await;
    assert_eq!(detail(&no_subject), "Give the conversation a topic.");
    assert_eq!(
        get_as(fx, "/v1/portal/messages", &fx.author).await.status,
        StatusCode::FORBIDDEN,
        "staff are not parents"
    );
    assert_eq!(
        get_as(fx, "/v1/portal/messages/not-an-id", &fx.mother)
            .await
            .status,
        StatusCode::NOT_FOUND
    );
}

async fn a_conversation_is_held_by_its_starter_and_hidden_from_the_others(fx: &Fx) {
    let c = start(fx, &fx.author, json!({"subject": "Held by author"})).await;
    let id = id_of(&c);
    assert_eq!(
        staff_view(fx, &fx.other, &id).await.status,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        staff_view(fx, &fx.accountant, &id).await.status,
        StatusCode::NOT_FOUND
    );
    for who in [&fx.admin, &fx.desk, &fx.author] {
        assert_eq!(
            staff_view(fx, who, &id).await.status,
            StatusCode::OK,
            "{}",
            who.user
        );
    }
    let theirs = get_as(fx, "/v1/messages", &fx.other).await;
    assert!(
        theirs.body["conversations"]
            .as_array()
            .unwrap()
            .iter()
            .all(|i| i["id"] != json!(id))
    );
    assert_eq!(
        staff_view(fx, &fx.owner_b, &id).await.status,
        StatusCode::NOT_FOUND
    );
    for world in [&fx.world, &fx.world.without_rls()] {
        for (method, path) in [
            ("GET", format!("/v1/messages/{id}")),
            ("POST", format!("/v1/messages/{id}/take")),
            ("POST", format!("/v1/messages/{id}/close")),
            ("POST", format!("/v1/messages/{id}/read")),
            ("POST", format!("/v1/messages/{id}/messages")),
        ] {
            let r = send(
                world,
                method,
                &path,
                &fx.owner_b.cookie,
                &json!({"body": "x"}),
            )
            .await;
            assert_eq!(r.status, StatusCode::NOT_FOUND, "{method} {path}");
        }
    }
}

async fn a_family_conversation_waits_for_someone_and_replying_takes_it(fx: &Fx) {
    let started = post_as(
        fx,
        "/v1/portal/messages",
        &fx.balas,
        json!({"childId": fx.bala, "subject": "From Bala's mother", "body": "Can we talk?"}),
    )
    .await;
    assert_eq!(started.status, StatusCode::CREATED, "{}", started.body);
    let id = started.body["conversation"]["id"]
        .as_str()
        .unwrap()
        .to_owned();
    assert_eq!(
        (
            started.body["conversation"]["canReply"].clone(),
            started.body["conversation"]["unread"].clone()
        ),
        (json!(true), json!(false))
    );
    let c = staff_view(fx, &fx.other, &id).await.body["conversation"].clone();
    assert_eq!(
        (
            c["participants"].clone(),
            c["startedBy"].clone(),
            c["unread"].clone(),
            c["canManage"].clone()
        ),
        (json!([]), json!("family"), json!(true), json!(false))
    );
    assert_eq!(c["createdByName"], json!("Person balas"));
    assert_eq!(
        staff_view(fx, &fx.author, &id).await.status,
        StatusCode::OK,
        "nobody holds it yet, so anyone who views messages sees it"
    );
    let unassigned = get_as(fx, "/v1/messages?scope=unassigned", &fx.accountant).await;
    assert!(
        unassigned.body["conversations"]
            .as_array()
            .unwrap()
            .iter()
            .any(|i| i["id"] == json!(id))
    );
    let replied = reply_as(fx, &fx.other, &id, json!({"body": "Yes, call me."})).await;
    assert_eq!(replied.status, StatusCode::CREATED, "{}", replied.body);
    assert_eq!(
        replied.body["conversation"]["participants"],
        json!([{"id": fx.other.member, "name": "Person other"}])
    );
    assert_eq!(
        staff_view(fx, &fx.author, &id).await.status,
        StatusCode::NOT_FOUND,
        "now held by someone else"
    );
    // The family's next message reaches whoever holds it, in their portal.
    let again = post_as(
        fx,
        &format!("/v1/portal/messages/{id}/messages"),
        &fx.balas,
        json!({"body": "Thank you"}),
    )
    .await;
    assert_eq!(again.status, StatusCode::CREATED);
    let to_staff: Vec<(String, String)> = sqlx::query_as(
        "select d.recipient_user_id, d.channel from message_delivery d join conversation_message m on m.id = d.message_id
          where m.conversation_id = $1 and m.side = 'family' and m.body = 'Thank you'")
        .bind(&id).fetch_all(&fx.world.owner).await.unwrap();
    assert_eq!(
        to_staff,
        [(fx.other.user.clone(), "app".to_owned())],
        "no email to staff, and none to the author who does not hold it"
    );
    let unread = staff_view(fx, &fx.other, &id).await.body["conversation"]["unread"].clone();
    assert_eq!(
        unread,
        json!(true),
        "the family's answer is unread until the holder opens it"
    );
    let listed = get_as(fx, "/v1/messages", &fx.admin).await;
    let item = listed.body["conversations"]
        .as_array()
        .unwrap()
        .iter()
        .find(|i| i["id"] == json!(id))
        .unwrap()
        .clone();
    assert_eq!(
        (
            item["unread"].clone(),
            item["lastSide"].clone(),
            item["lastPreview"].clone()
        ),
        (json!(true), json!("family"), json!("Thank you"))
    );
    assert_eq!(
        post_as(fx, &format!("/v1/messages/{id}/read"), &fx.admin, json!({}))
            .await
            .status,
        StatusCode::NO_CONTENT
    );
    let after = get_as(fx, "/v1/messages", &fx.admin).await;
    assert_eq!(
        after.body["conversations"]
            .as_array()
            .unwrap()
            .iter()
            .find(|i| i["id"] == json!(id))
            .unwrap()["unread"],
        json!(false)
    );
}

async fn a_conversation_is_taken_by_asking(fx: &Fx) {
    let id = id_of(&start(fx, &fx.author, json!({"subject": "Take me"})).await);
    let taken = post_as(fx, &format!("/v1/messages/{id}/take"), &fx.admin, json!({})).await;
    assert_eq!(taken.status, StatusCode::OK, "{}", taken.body);
    let held: Vec<&str> = taken.body["conversation"]["participants"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| p["id"].as_str().unwrap())
        .collect();
    assert_eq!(held.len(), 2);
    assert_eq!(
        taken.body["conversation"]["messageCount"],
        json!(1),
        "taking is not replying"
    );
    assert_eq!(
        post_as(fx, &format!("/v1/messages/{id}/take"), &fx.admin, json!({}))
            .await
            .status,
        StatusCode::OK,
        "again changes nothing"
    );
    assert_eq!(
        fx.world
            .count(&format!(
                "select count(*) from conversation_staff where conversation_id = '{id}'"
            ))
            .await,
        2
    );
}

async fn who_holds_a_conversation_is_named_by_those_who_may(fx: &Fx) {
    let started = post_as(
        fx,
        "/v1/portal/messages",
        &fx.balas,
        json!({"childId": fx.bala, "subject": "Participants", "body": "Hello"}),
    )
    .await;
    let id = started.body["conversation"]["id"]
        .as_str()
        .unwrap()
        .to_owned();
    let path = format!("/v1/messages/{id}/participants");
    async fn put(fx: &Fx, path: &str, who: &Person, ids: Value) -> Reply {
        send(
            &fx.world,
            "PUT",
            path,
            &who.cookie,
            &json!({"memberIds": ids}),
        )
        .await
    }
    let denied = put(fx, &path, &fx.other, json!([fx.other.member])).await;
    assert_eq!(
        (denied.status, detail(&denied)),
        (
            StatusCode::FORBIDDEN,
            "Only someone who holds this conversation, or who may read them all, can do that."
        )
    );
    let named = put(
        fx,
        &path,
        &fx.admin,
        json!([fx.author.member, fx.author.member, fx.other.member]),
    )
    .await;
    assert_eq!(named.status, StatusCode::OK, "{}", named.body);
    assert_eq!(
        named.body["conversation"]["participants"]
            .as_array()
            .unwrap()
            .len(),
        2,
        "named twice is held once"
    );
    assert_eq!(named.body["conversation"]["canManage"], json!(true));
    // A holder passes it on, but cannot leave it with nobody.
    let nobody = put(fx, &path, &fx.author, json!([])).await;
    assert_eq!(
        (nobody.status, detail(&nobody)),
        (
            StatusCode::BAD_REQUEST,
            "Name at least one person to hold it."
        )
    );
    let passed = put(fx, &path, &fx.author, json!([fx.other.member])).await;
    assert_eq!(
        passed.status,
        StatusCode::NOT_FOUND,
        "the legacy kept the change, then told them it was gone: {}",
        passed.body
    );
    assert_eq!(
        staff_view(fx, &fx.author, &id).await.status,
        StatusCode::NOT_FOUND,
        "they let go of it"
    );
    assert_eq!(
        staff_view(fx, &fx.other, &id).await.body["conversation"]["canManage"],
        json!(true),
        "and it was passed on"
    );
    assert_eq!(
        put(fx, &path, &fx.admin, json!([])).await.status,
        StatusCode::OK,
        "whoever reads them all may leave it unheld"
    );
    assert_eq!(staff_view(fx, &fx.author, &id).await.status, StatusCode::OK);
    // Only staff of this institution.
    let outsider = put(fx, &path, &fx.admin, json!([fx.owner_b.member])).await;
    assert_eq!(
        (outsider.status, detail(&outsider)),
        (StatusCode::NOT_FOUND, "One of those people was not found.")
    );
    let parent = put(fx, &path, &fx.admin, json!([fx.mother.member])).await;
    assert_eq!(
        parent.status,
        StatusCode::NOT_FOUND,
        "a parent holds nothing"
    );
    let unknown = put(fx, &path, &fx.admin, json!([uuid(5, 5)])).await;
    assert_eq!(unknown.status, StatusCode::NOT_FOUND);
    let many: Vec<String> = (0..21).map(|n| format!("member-{n}")).collect();
    let too_many = put(fx, &path, &fx.admin, json!(many)).await;
    assert_eq!(
        (too_many.status, detail(&too_many)),
        (
            StatusCode::BAD_REQUEST,
            "A conversation is held by at most 20 people."
        )
    );
    let bad = put(fx, &path, &fx.admin, json!("x")).await;
    assert_eq!(bad.status, StatusCode::BAD_REQUEST);
    assert_eq!(
        fx.world
            .count(&format!(
                "select count(*) from conversation_staff where conversation_id = '{id}'"
            ))
            .await,
        0,
        "the failed attempts changed nothing"
    );
}

async fn replying_moves_on_and_reaches_the_family_again(fx: &Fx) {
    let id = id_of(&start(fx, &fx.author, json!({"subject": "Replying"})).await);
    let replied = reply_as(
        fx,
        &fx.author,
        &id,
        json!({"body": "  A second word.  ", "urgent": true}),
    )
    .await;
    assert_eq!(replied.status, StatusCode::CREATED, "{}", replied.body);
    let c = &replied.body["conversation"];
    assert_eq!(
        (
            c["messageCount"].clone(),
            c["lastPreview"].clone(),
            c["urgent"].clone(),
            c["messages"][1]["body"].clone()
        ),
        (
            json!(2),
            json!("A second word."),
            json!(true),
            json!("A second word.")
        )
    );
    assert_eq!(stages(c, 1).len(), 4);
    let parent = post_as(
        fx,
        &format!("/v1/portal/messages/{id}/messages"),
        &fx.mother,
        json!({"body": "Got it"}),
    )
    .await;
    assert_eq!(parent.status, StatusCode::CREATED);
    assert_eq!(
        parent.body["conversation"]["messages"][2]["acknowledgedAt"],
        Value::Null
    );
    let staff = staff_view(fx, &fx.author, &id).await;
    assert_eq!(
        (
            staff.body["conversation"]["unread"].clone(),
            staff.body["conversation"]["messages"][2]["side"].clone(),
            staff.body["conversation"]["messages"][2]["authorName"].clone()
        ),
        (json!(true), json!("family"), json!("Person mother"))
    );
    assert_eq!(
        stages(&staff.body["conversation"], 2).len(),
        1,
        "one portal delivery to the member of staff who holds it"
    );
    let empty = reply_as(fx, &fx.author, &id, json!({"body": " "})).await;
    assert_eq!(detail(&empty), "Write the message.");
    let nowhere = reply_as(fx, &fx.author, &uuid(8, 8), json!({"body": "x"})).await;
    assert_eq!(nowhere.status, StatusCode::NOT_FOUND);
}

async fn a_conversation_stops_at_its_limit(fx: &Fx) {
    let id = id_of(&start(fx, &fx.author, json!({"subject": "Limit"})).await);
    sqlx::query("update conversation set message_count = 499 where id = $1")
        .bind(&id)
        .execute(&fx.world.owner)
        .await
        .unwrap();
    assert_eq!(
        reply_as(fx, &fx.author, &id, json!({"body": "The 500th"}))
            .await
            .status,
        StatusCode::CREATED
    );
    let full = reply_as(fx, &fx.author, &id, json!({"body": "One too many"})).await;
    assert_eq!(
        (full.status, detail(&full)),
        (
            StatusCode::CONFLICT,
            "A conversation holds at most 500 messages. Start a new one."
        )
    );
    let family = post_as(
        fx,
        &format!("/v1/portal/messages/{id}/messages"),
        &fx.mother,
        json!({"body": "Also too many"}),
    )
    .await;
    assert_eq!(family.status, StatusCode::CONFLICT);

    let racing = id_of(&start(fx, &fx.author, json!({"subject": "Two at once"})).await);
    sqlx::query("update conversation set message_count = 499 where id = $1")
        .bind(&racing)
        .execute(&fx.world.owner)
        .await
        .unwrap();
    slow_inserts(&fx.world, "conversation_message", 0.3).await;
    let path = format!("/v1/messages/{racing}/messages");
    let replies = join_all(2, |n| {
        post_as(fx, &path, &fx.author, json!({"body": format!("reply {n}")}))
    })
    .await;
    calm(&fx.world, "conversation_message").await;
    let created = replies
        .iter()
        .filter(|r| r.status == StatusCode::CREATED)
        .count();
    let conflicts = replies
        .iter()
        .filter(|r| r.status == StatusCode::CONFLICT)
        .count();
    assert_eq!(
        (created, conflicts),
        (1, 1),
        "{:?}",
        replies.iter().map(|r| r.status).collect::<Vec<_>>()
    );
    let count: i32 = sqlx::query_scalar("select message_count from conversation where id = $1")
        .bind(&racing)
        .fetch_one(&fx.world.owner)
        .await
        .unwrap();
    assert_eq!(count, 500);
    let kept = fx
        .world
        .count(&format!(
            "select count(*) from conversation_message where conversation_id = '{racing}'"
        ))
        .await;
    assert_eq!(kept, 2, "the first message and the one reply that fitted");
}

async fn closing_stops_replies_and_can_be_undone(fx: &Fx) {
    let id = id_of(&start(fx, &fx.author, json!({"subject": "Closing"})).await);
    async fn close(fx: &Fx, id: &str, who: &Person) -> Reply {
        post_as(fx, &format!("/v1/messages/{id}/close"), who, json!({})).await
    }
    let closed = close(fx, &id, &fx.author).await;
    assert_eq!(
        (closed.status, closed.body["conversation"]["status"].clone()),
        (StatusCode::OK, json!("closed"))
    );
    let stopped = reply_as(fx, &fx.author, &id, json!({"body": "late"})).await;
    assert_eq!(
        (stopped.status, detail(&stopped)),
        (StatusCode::CONFLICT, "This conversation is closed.")
    );
    let family = post_as(
        fx,
        &format!("/v1/portal/messages/{id}/messages"),
        &fx.mother,
        json!({"body": "late"}),
    )
    .await;
    assert_eq!(
        (family.status, detail(&family)),
        (StatusCode::CONFLICT, "This conversation is closed.")
    );
    let shown = get_as(fx, &format!("/v1/portal/messages/{id}"), &fx.mother).await;
    assert_eq!(shown.body["conversation"]["canReply"], json!(false));
    let twice = close(fx, &id, &fx.author).await;
    assert_eq!(
        (twice.status, detail(&twice)),
        (StatusCode::CONFLICT, "It is already closed.")
    );
    let reopened = post_as(
        fx,
        &format!("/v1/messages/{id}/reopen"),
        &fx.author,
        json!({}),
    )
    .await;
    assert_eq!(reopened.body["conversation"]["status"], json!("open"));
    let again = post_as(
        fx,
        &format!("/v1/messages/{id}/reopen"),
        &fx.author,
        json!({}),
    )
    .await;
    assert_eq!(
        (again.status, detail(&again)),
        (StatusCode::CONFLICT, "It is already open.")
    );
    assert_eq!(
        reply_as(fx, &fx.author, &id, json!({"body": "back"}))
            .await
            .status,
        StatusCode::CREATED
    );
    let closed_at: Option<String> =
        sqlx::query_scalar("select closed_at::text from conversation where id = $1")
            .bind(&id)
            .fetch_one(&fx.world.owner)
            .await
            .unwrap();
    assert_eq!(closed_at, None, "reopening clears the day it was closed");

    // Someone who may see a conversation but does not hold it may not close it.
    let unheld = post_as(
        fx,
        "/v1/portal/messages",
        &fx.balas,
        json!({"childId": fx.bala, "subject": "Unheld", "body": "Hello"}),
    )
    .await;
    let unheld_id = unheld.body["conversation"]["id"]
        .as_str()
        .unwrap()
        .to_owned();
    let refused = post_as(
        fx,
        &format!("/v1/messages/{unheld_id}/close"),
        &fx.other,
        json!({}),
    )
    .await;
    assert_eq!(
        (refused.status, refused.code()),
        (StatusCode::FORBIDDEN, "forbidden")
    );
    assert_eq!(
        post_as(
            fx,
            &format!("/v1/messages/{unheld_id}/close"),
            &fx.admin,
            json!({})
        )
        .await
        .status,
        StatusCode::OK,
        "whoever reads them all may"
    );
}

async fn finding_conversations(fx: &Fx) {
    let base = fx.world.count("select count(*) from conversation").await;
    let a = id_of(&start(fx, &fx.accountant, json!({"subject": "Zeppelin trip"})).await);
    let b = id_of(
        &start(
            fx,
            &fx.accountant,
            json!({"studentId": fx.bala, "subject": "Marks of Bala"}),
        )
        .await,
    );
    post_as(
        fx,
        &format!("/v1/messages/{b}/close"),
        &fx.accountant,
        json!({}),
    )
    .await;
    let list = |who: &Person, query: &str| {
        let (cookie, query) = (who.cookie.clone(), query.to_owned());
        async move {
            let r = fx
                .world
                .get(&format!("/v1/messages?{query}"), &cookie)
                .await;
            assert_eq!(r.status, StatusCode::OK, "{}", r.body);
            let ids: Vec<String> = r.body["conversations"]
                .as_array()
                .unwrap()
                .iter()
                .map(|i| i["id"].as_str().unwrap().to_owned())
                .collect();
            (ids, r.body)
        }
    };
    let (mine, _) = list(&fx.accountant, "scope=mine").await;
    assert!(mine.contains(&a) && mine.contains(&b));
    assert_eq!(
        list(&fx.accountant, "scope=mine&status=closed").await.0,
        [b.clone()]
    );
    assert_eq!(list(&fx.accountant, "q=zeppelin").await.0, [a.clone()]);
    assert_eq!(
        list(&fx.accountant, "q=BALA").await.0.first(),
        Some(&b),
        "the child's name is searched too"
    );
    let (others, _) = list(&fx.other, "scope=mine").await;
    assert!(!others.contains(&a) && !others.contains(&b), "not theirs");
    assert_eq!(
        list(&fx.accountant, "q=%25").await.0.len(),
        0,
        "a percent sign is text, not a wildcard"
    );
    let (_, whole) = list(&fx.admin, "").await;
    assert_eq!(whole["total"], json!(base + 2));
    assert!(
        whole["counts"]["open"].as_i64().unwrap() >= 1
            && whole["counts"]["mine"].is_i64()
            && whole["counts"]["unread"].is_i64()
            && whole["counts"]["unassigned"].is_i64()
    );
    let (newest, _) = list(&fx.admin, "limit=1").await;
    assert_eq!(newest, [b.clone()], "the newest first");
    assert_eq!(list(&fx.admin, "limit=1&offset=1").await.0, [a.clone()]);
    let (unread, _) = list(&fx.admin, "unread=1").await;
    assert!(
        unread.contains(&a) && unread.contains(&b),
        "an administrator has not opened what the accountant wrote"
    );
    assert!(
        !list(&fx.accountant, "unread=1").await.0.contains(&a),
        "the writer opened their own"
    );
    for bad in [
        "scope=everyone",
        "status=gone",
        "unread=0",
        "limit=0",
        "limit=201",
        "offset=-1",
    ] {
        assert_eq!(
            fx.world
                .get(&format!("/v1/messages?{bad}"), &fx.admin.cookie)
                .await
                .status,
            StatusCode::BAD_REQUEST,
            "{bad}"
        );
    }
    assert_eq!(
        list(&fx.admin, "scope=&status=").await.1["total"],
        whole["total"],
        "blank filters are no filters"
    );
}

async fn what_is_said_is_kept_and_goes_with_the_child(fx: &Fx) {
    let c = start(
        fx,
        &fx.author,
        json!({"subject": "  Spaced topic  ", "body": "  Line one\n\nLine two  "}),
    )
    .await;
    assert_eq!(
        (
            c["subject"].clone(),
            c["messages"][0]["body"].clone(),
            c["messages"][0]["authorName"].clone(),
            c["createdByName"].clone()
        ),
        (
            json!("Spaced topic"),
            json!("Line one\n\nLine two"),
            json!("Person author"),
            json!("Person author")
        )
    );
    assert_eq!(c["lastPreview"], json!("Line one Line two"));
    let id = id_of(&c);
    sqlx::query("delete from student where id = $1")
        .bind(&fx.chitra)
        .execute(&fx.world.owner)
        .await
        .unwrap();
    let gone = start(
        fx,
        &fx.author,
        json!({"studentId": fx.bala, "subject": "Goes with the child"}),
    )
    .await;
    let gone_id = id_of(&gone);
    sqlx::query("delete from student where id = $1")
        .bind(&fx.bala)
        .execute(&fx.world.owner)
        .await
        .unwrap();
    let left = fx.world.count(&format!("select (select count(*) from conversation where id = '{gone_id}') + (select count(*) from conversation_message where conversation_id = '{gone_id}') + (select count(*) from message_delivery d join conversation_message m on m.id = d.message_id where m.conversation_id = '{gone_id}')")).await;
    assert_eq!(
        left, 0,
        "a deleted child takes its messages and deliveries with it"
    );
    assert_eq!(staff_view(fx, &fx.author, &id).await.status, StatusCode::OK);
}

async fn the_roles_decide_who_may_do_what(fx: &Fx) {
    let c = start(fx, &fx.accountant, json!({"subject": "Roles"})).await;
    let id = id_of(&c);
    let status = |r: Reply| r.status;
    assert_eq!(
        status(get_as(fx, "/v1/messages", &fx.reader).await),
        StatusCode::FORBIDDEN
    );
    assert_eq!(
        status(get_as(fx, "/v1/messages", &fx.gate).await),
        StatusCode::FORBIDDEN
    );
    assert_eq!(
        status(
            post_as(
                fx,
                "/v1/messages",
                &fx.reader,
                json!({"studentId": fx.asha, "subject": "x", "body": "y"})
            )
            .await
        ),
        StatusCode::FORBIDDEN
    );
    assert_eq!(
        status(get_as(fx, "/v1/messages", &fx.mother).await),
        StatusCode::FORBIDDEN,
        "a parent has no staff permission"
    );
    assert_eq!(
        status(fx.world.call("GET", "/v1/messages", None, &[], None).await),
        StatusCode::UNAUTHORIZED
    );
    assert_eq!(
        status(
            fx.world
                .call("GET", "/v1/portal/messages", None, &[], None)
                .await
        ),
        StatusCode::UNAUTHORIZED
    );
    assert_eq!(
        status(get_as(fx, "/v1/messages", &fx.accountant).await),
        StatusCode::OK
    );
    assert_eq!(
        status(
            post_as(
                fx,
                &format!("/v1/messages/{id}/read"),
                &fx.reader,
                json!({})
            )
            .await
        ),
        StatusCode::FORBIDDEN
    );
    assert_eq!(
        status(get_as(fx, "/v1/messages/not-an-id", &fx.admin).await),
        StatusCode::NOT_FOUND
    );
}

/// A failure while writing the delivery log undoes the message, the conversation and the taking.
async fn a_failure_undoes_the_whole_request(fx: &Fx) {
    let before = fx.world.count("select (select count(*) from conversation) + (select count(*) from conversation_message) + (select count(*) from conversation_staff)").await;
    fail_inserts(&fx.world, "message_delivery").await;
    let failed = post_as(
        fx,
        "/v1/messages",
        &fx.author,
        json!({"studentId": fx.asha, "subject": "Doomed", "body": "x"}),
    )
    .await;
    assert_eq!(failed.status, StatusCode::INTERNAL_SERVER_ERROR);
    calm(&fx.world, "message_delivery").await;
    let after = fx.world.count("select (select count(*) from conversation) + (select count(*) from conversation_message) + (select count(*) from conversation_staff)").await;
    assert_eq!(before, after, "no conversation, no message, no holder");

    let started = post_as(
        fx,
        "/v1/portal/messages",
        &fx.balas,
        json!({"childId": fx.bala, "subject": "Reply fails", "body": "Hello"}),
    )
    .await;
    let id = started.body["conversation"]["id"]
        .as_str()
        .unwrap()
        .to_owned();
    fail_inserts(&fx.world, "conversation_message").await;
    let failed = reply_as(fx, &fx.other, &id, json!({"body": "Doomed reply"})).await;
    calm(&fx.world, "conversation_message").await;
    assert_eq!(failed.status, StatusCode::INTERNAL_SERVER_ERROR);
    assert_eq!(
        fx.world
            .count(&format!(
                "select count(*) from conversation_staff where conversation_id = '{id}'"
            ))
            .await,
        0,
        "the taking went with it"
    );
    let count: i32 = sqlx::query_scalar("select message_count from conversation where id = $1")
        .bind(&id)
        .fetch_one(&fx.world.owner)
        .await
        .unwrap();
    assert_eq!(count, 1);
}

#[tokio::test]
async fn messages_end_to_end() {
    let server = TempPostgres::start().await.unwrap();
    let fx = kit::school(&server).await;
    the_message_is_in_the_portal_and_the_mail_waits(&fx).await;
    an_urgent_message_is_marked(&fx).await;
    a_message_must_say_something_to_a_child_who_is_there(&fx).await;
    a_parent_opens_and_confirms_in_the_portal(&fx).await;
    a_parent_reaches_only_their_own_children(&fx).await;
    a_conversation_is_held_by_its_starter_and_hidden_from_the_others(&fx).await;
    a_family_conversation_waits_for_someone_and_replying_takes_it(&fx).await;
    a_conversation_is_taken_by_asking(&fx).await;
    who_holds_a_conversation_is_named_by_those_who_may(&fx).await;
    replying_moves_on_and_reaches_the_family_again(&fx).await;
    a_conversation_stops_at_its_limit(&fx).await;
    closing_stops_replies_and_can_be_undone(&fx).await;
    finding_conversations(&fx).await;
    the_roles_decide_who_may_do_what(&fx).await;
    a_failure_undoes_the_whole_request(&fx).await;
    what_is_said_is_kept_and_goes_with_the_child(&fx).await;
}
