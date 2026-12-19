//! Forms end to end: the real router and SQL on a private PostgreSQL, as the unprivileged role.
//! Each case repeats something the legacy `forms.e2e-spec.ts` promises: a form that goes out as a
//! frozen version to the people it is for, answers only the right people can read, a parent who
//! answers for their own children and nobody else's, anonymity that keeps no link back, consent
//! that can be asked again and taken back, and answers that are erased when their time is up.

#![allow(
    clippy::needless_pass_by_value,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::too_many_lines
)]

#[path = "../support/mod.rs"]
mod support;

use http::StatusCode;
use persistence::testing::TempPostgres;
use serde_json::{Value, json};
use support::{Reply, World};

const A: &str = "w-aaaaaaaa";
const B: &str = "w-bbbbbbbb";
const PURPOSE: &str = "To plan the trip and order what it needs";
const CONSENT: &str = "We keep this to look after your child on the trip and for no other reason.";

struct Person {
    cookie: String,
    member: String,
}

struct Fx {
    world: World,
    owner: String,
    admin: Person,
    author: Person,
    other: Person,
    reviewer: Person,
    mother: String,
    father: String,
    other_parent: String,
    owner_b: String,
    class_a: String,
    class_b: String,
    a1: String,
    a2: String,
    b1: String,
}

fn uuid(kind: u32, n: u32) -> String {
    format!("00000000-0000-4000-{kind:04}-{n:012}")
}

async fn fixture(server: &TempPostgres) -> Fx {
    let world = World::new(server).await;
    sqlx::raw_sql(include_str!(
        "../../../../crates/persistence/rls/parts/people/admissions.sql"
    ))
    .execute(&world.owner)
    .await
    .unwrap();
    let (founder_a, owner) = world.person("founder-a").await;
    let (founder_b, owner_b) = world.person("founder-b").await;
    world.workspace(A, &founder_a).await;
    world.workspace(B, &founder_b).await;
    world.member(A, &founder_a, "owner").await;
    world.member(B, &founder_b, "owner").await;
    let staff = |label: &'static str, role: &'static str| {
        let world = &world;
        async move {
            let (member, cookie) = world.staff_member(A, label, role).await;
            Person { cookie, member }
        }
    };
    let admin = staff("admin", "admin").await;
    let author = staff("author", "teacher").await;
    let other = staff("other", "teacher").await;
    let reviewer = staff("reviewer", "teacher").await;
    let mut parents = Vec::new();
    for label in ["mother", "father", "other-parent"] {
        let (_, cookie) = world.staff_member(A, label, "guardian").await;
        sqlx::query("update \"user\" set email_verified = true where id = $1")
            .bind(format!("u-{label}"))
            .execute(&world.owner)
            .await
            .unwrap();
        parents.push(cookie);
    }
    let (class_a, class_b) = (uuid(1, 1), uuid(1, 2));
    for (id, name, workspace) in [(&class_a, "A", A), (&class_b, "B", A)] {
        sqlx::query("insert into school_class (id, workspace_id, name) values ($1, $2, $3)")
            .bind(id)
            .bind(workspace)
            .bind(name)
            .execute(&world.owner)
            .await
            .unwrap();
    }
    let person = |n: u32,
                  first: &'static str,
                  class: String,
                  status: &'static str,
                  email: Option<String>| {
        let world = &world;
        async move {
            let id = uuid(2, n);
            sqlx::query("insert into student (id, workspace_id, first_name, last_name, class_id, status) values ($1, $2, $3, 'Rao', $4, $5)")
                .bind(&id).bind(A).bind(first).bind(class).bind(status)
                .execute(&world.owner).await.unwrap();
            if let Some(email) = email {
                sqlx::query("insert into guardian (id, student_id, name, email) values ($1, $2, 'Guardian', $3)")
                    .bind(uuid(3, n)).bind(&id).bind(email)
                    .execute(&world.owner).await.unwrap();
            }
            id
        }
    };
    let a1 = person(
        1,
        "Asha",
        class_a.clone(),
        "active",
        Some("u-mother@example.test".into()),
    )
    .await;
    let a2 = person(
        2,
        "Bala",
        class_a.clone(),
        "active",
        Some("u-other-parent@example.test".into()),
    )
    .await;
    let b1 = person(3, "Chitra", class_b.clone(), "active", None).await;
    // Dev has left; his mother's account is the father's too.
    let _gone = person(
        4,
        "Dev",
        class_a.clone(),
        "former",
        Some("dev@example.test".into()),
    )
    .await;
    sqlx::query("insert into guardian (id, student_id, name, email) values ($1, $2, 'Father', 'u-father@example.test')")
        .bind(uuid(3, 9))
        .bind(&a1)
        .execute(&world.owner)
        .await
        .unwrap();
    let mut parents = parents.into_iter();
    Fx {
        world,
        owner,
        admin,
        author,
        other,
        reviewer,
        mother: parents.next().unwrap(),
        father: parents.next().unwrap(),
        other_parent: parents.next().unwrap(),
        owner_b,
        class_a,
        class_b,
        a1,
        a2,
        b1,
    }
}

fn question(id: &str, kind: &str, label: &str, why: &str, required: bool) -> Value {
    json!({"id": id, "type": kind, "label": label, "why": why, "help": "", "required": required,
           "sensitive": false, "options": if kind == "choice" { json!(["S", "M", "L"]) } else { json!([]) },
           "min": null, "max": null})
}

/// `base` with the fields of `over` written over it.
fn with(mut base: Value, over: &Value) -> Value {
    for (key, value) in over.as_object().unwrap() {
        base[key] = value.clone();
    }
    base
}

fn size() -> Value {
    question(
        "size0001",
        "choice",
        "Shirt size",
        "To order the right sizes",
        true,
    )
}

fn note() -> Value {
    question(
        "note0001",
        "text",
        "Anything we should know?",
        "So the trip can be planned",
        false,
    )
}

trait Raw {
    /// The body of a GET as text, for a file that is not JSON.
    async fn csv(&self, path: &str, cookie: &str) -> String;
}

impl Raw for World {
    async fn csv(&self, path: &str, cookie: &str) -> String {
        let request = http::Request::builder()
            .uri(path)
            .header("cookie", cookie)
            .body(axum::body::Body::empty())
            .unwrap();
        let response = tower::ServiceExt::oneshot(self.router.clone(), request)
            .await
            .unwrap();
        let bytes = http_body_util::BodyExt::collect(response.into_body())
            .await
            .unwrap()
            .to_bytes();
        String::from_utf8(bytes.to_vec()).unwrap()
    }
}

fn said(reply: &Reply) -> &str {
    reply.body["detail"].as_str().unwrap_or_default()
}

impl Fx {
    fn trip(extra: &Value) -> Value {
        with(
            json!({"name": "Trip", "kind": "form", "purpose": PURPOSE, "questions": [size(), note()]}),
            extra,
        )
    }

    async fn draft(&self, extra: Value) -> String {
        let reply = self
            .world
            .post("/v1/forms", &self.author.cookie, &Self::trip(&extra))
            .await;
        assert_eq!(reply.status, StatusCode::CREATED, "{:?}", reply.body);
        reply.body["form"]["id"].as_str().unwrap().to_owned()
    }

    async fn published(&self, extra: Value) -> String {
        let id = self.draft(extra).await;
        let reply = self.publish(&id).await;
        assert_eq!(reply.status, StatusCode::OK, "{:?}", reply.body);
        id
    }

    async fn publish(&self, id: &str) -> Reply {
        self.world
            .post(
                &format!("/v1/forms/{id}/publish"),
                &self.author.cookie,
                &json!({}),
            )
            .await
    }

    async fn put(&self, id: &str, who: &str, body: Value) -> Reply {
        self.world
            .call(
                "PUT",
                &format!("/v1/forms/{id}"),
                Some(who),
                &[("content-type", "application/json")],
                Some(&body),
            )
            .await
    }

    async fn answer(&self, who: &str, form: &str, child: &str, body: Value) -> Reply {
        self.world
            .call(
                "PUT",
                &format!("/v1/portal/forms/{form}/children/{child}"),
                Some(who),
                &[("content-type", "application/json")],
                Some(&body),
            )
            .await
    }

    async fn state_of(&self, form: &str, child: &str) -> Option<String> {
        let list = self
            .world
            .get(&format!("/v1/forms/{form}/recipients"), &self.admin.cookie)
            .await;
        list.body["recipients"]
            .as_array()?
            .iter()
            .find(|r| r["person"]["id"] == child)
            .map(|r| r["state"].as_str().unwrap().to_owned())
    }
}

fn answers(extra: Value) -> Value {
    json!({"answers": with(json!({"size0001": "M"}), &extra)})
}

async fn writing_a_form(f: &Fx) {
    let w = &f.world;
    let id = f.draft(json!({})).await;
    let get = |who: &str| {
        let path = format!("/v1/forms/{id}");
        let who = who.to_owned();
        async move { w.get(&path, &who).await }
    };
    let seen = get(&f.author.cookie).await;
    assert_eq!(
        (
            seen.body["form"]["status"].as_str(),
            seen.body["form"]["canManage"].as_bool()
        ),
        (Some("draft"), Some(true))
    );
    assert_eq!(get(&f.admin.cookie).await.body["form"]["canManage"], true);
    assert_eq!(
        get(&f.other.cookie).await.status,
        StatusCode::NOT_FOUND,
        "a draft is private"
    );
    let list = |who: &str| {
        let who = who.to_owned();
        async move {
            w.get("/v1/forms", &who).await.body["forms"]
                .as_array()
                .unwrap()
                .iter()
                .map(|f| f["id"].as_str().unwrap().to_owned())
                .collect::<Vec<_>>()
        }
    };
    assert!(!list(&f.other.cookie).await.contains(&id));
    assert!(list(&f.admin.cookie).await.contains(&id));
    let named = f
        .put(&id, &f.author.cookie, json!({"reviewerIds": [uuid(9, 1)]}))
        .await;
    assert_eq!(
        said(&named),
        "One of those people was not found.",
        "no such member"
    );
    let member_id = f.reviewer.member.clone();
    sqlx::query("update workspace_member set id = $2 where id = $1")
        .bind(&member_id)
        .bind(uuid(4, 1))
        .execute(&w.owner)
        .await
        .unwrap();
    let reviewer = uuid(4, 1);
    let ok = f
        .put(&id, &f.author.cookie, json!({"reviewerIds": [reviewer]}))
        .await;
    assert_eq!(ok.status, StatusCode::OK, "{:?}", ok.body);
    assert_eq!(
        get(&f.reviewer.cookie).await.body["form"]["canManage"],
        true
    );
    assert_eq!(ok.body["form"]["reviewers"][0]["id"], reviewer);
    for (body, sentence) in [
        (json!({"name": "  "}), "Give the form a name."),
        (
            json!({"name": "Consent", "kind": "consent", "anonymous": true}),
            "A consent form has to say who agreed, so it cannot be anonymous.",
        ),
        (
            json!({"name": "Years", "retentionDays": 99999}),
            "retentionDays must not be greater than 3650",
        ),
        (
            json!({"name": "Bad", "questions": [{"id": "x", "type": "nonsense"}]}),
            "A question has an unknown type.",
        ),
        (
            json!({"name": "Bad", "questions": ["text"]}),
            "A question was not written as a question.",
        ),
        (
            json!({"name": "Bad", "closesOn": "2026-13-45"}),
            "Choose the last day it takes answers, or leave it empty.",
        ),
        (
            json!({"name": "Bad", "allClasses": false, "classIds": []}),
            "Choose who it is for, or send it to everyone.",
        ),
        (
            json!({"name": "Bad", "questions": [{"id": "x", "type": "text"}]}),
            "Question 1 has no valid identity.",
        ),
    ] {
        let reply = w.post("/v1/forms", &f.author.cookie, &body).await;
        assert_eq!(
            (reply.status, said(&reply)),
            (StatusCode::BAD_REQUEST, sentence),
            "{body}"
        );
    }
    // Another institution's reviewer or group cannot be named.
    let outsider = w
        .post(
            "/v1/forms",
            &f.author.cookie,
            &json!({"name": "X", "reviewerIds": [uuid(9, 9)]}),
        )
        .await;
    assert_eq!(outsider.status, StatusCode::NOT_FOUND);
    let strange = w
        .post(
            "/v1/forms",
            &f.author.cookie,
            &json!({"name": "X", "allClasses": false, "classIds": [uuid(9, 8)]}),
        )
        .await;
    assert_eq!(
        (strange.status, said(&strange)),
        (
            StatusCode::NOT_FOUND,
            "One of those {group.many} was not found."
        )
    );
    // Only whoever wrote it, a reviewer or those who delete forms change it.
    let changed = f
        .put(&id, &f.other.cookie, json!({"name": "Mine now"}))
        .await;
    assert_eq!(changed.status, StatusCode::FORBIDDEN);
    assert_eq!(
        w.post(
            &format!("/v1/forms/{id}/publish"),
            &f.other.cookie,
            &json!({})
        )
        .await
        .status,
        StatusCode::FORBIDDEN
    );
    let admin = f
        .put(&id, &f.admin.cookie, json!({"name": "Renamed by admin"}))
        .await;
    assert_eq!(admin.body["form"]["name"], "Renamed by admin");
    assert_eq!(
        w.get("/v1/forms/not-an-id", &f.admin.cookie).await.status,
        StatusCode::NOT_FOUND
    );
}

async fn publishing_needs_reasons(f: &Fx) {
    let w = &f.world;
    for (extra, sentence) in [
        (
            json!({"purpose": ""}),
            "Say what the answers are collected for.",
        ),
        (
            json!({"questions": [question("q0001", "text", "Size", "", true)]}),
            "Question 1 needs the reason it is asked.",
        ),
        (
            json!({"questions": [with(question("q0001", "text", "Size", "To keep them safe", true), &json!({"sensitive": true}))]}),
            "Question 1 is sensitive, so the form needs consent text.",
        ),
        (json!({"questions": []}), "Ask at least one question."),
        (
            json!({"closesOn": "2020-01-01"}),
            "The last day it takes answers has passed. Choose a later day.",
        ),
        (
            json!({"kind": "poll", "consentText": CONSENT, "questions": [question("poll0001", "yesNo", "Yes?", "To count", true)]}),
            "A poll takes no consent text. Use a consent form to ask permission.",
        ),
    ] {
        let id = f.draft(extra.clone()).await;
        let reply = f.publish(&id).await;
        assert_eq!(
            (reply.status, said(&reply)),
            (StatusCode::BAD_REQUEST, sentence),
            "{extra}"
        );
    }
    let id = f.draft(json!({})).await;
    assert_eq!(
        w.post(
            &format!("/v1/forms/{id}/publish"),
            &f.author.cookie,
            &json!({})
        )
        .await
        .status,
        StatusCode::OK
    );
}

async fn sending(f: &Fx) {
    let w = &f.world;
    let id = f.published(json!({})).await;
    let list = w
        .get(&format!("/v1/forms/{id}/recipients"), &f.admin.cookie)
        .await;
    let mut ids: Vec<&str> = list.body["recipients"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r["person"]["id"].as_str().unwrap())
        .collect();
    ids.sort_unstable();
    let mut want = vec![f.a1.as_str(), f.a2.as_str(), f.b1.as_str()];
    want.sort_unstable();
    assert_eq!(
        ids, want,
        "everyone it is for, once, and never someone who has left"
    );
    assert_eq!(list.body["counts"]["recipients"], 3);
    assert_eq!(list.body["counts"]["waiting"], 3);
    assert_eq!(list.body["counts"]["reachable"], 2);
    assert_eq!(list.body["counts"]["unreachable"], 1);
    let sent = w.get(&format!("/v1/forms/{id}"), &f.author.cookie).await;
    assert_eq!(
        (
            sent.body["form"]["status"].as_str(),
            sent.body["form"]["version"].as_i64(),
            sent.body["form"]["recipients"].as_i64()
        ),
        (Some("open"), Some(1), Some(3))
    );
    let again = f.publish(&id).await;
    assert_eq!(
        (again.status, said(&again)),
        (
            StatusCode::CONFLICT,
            "Nothing has changed since it was last published."
        )
    );

    // Only the groups it names.
    let grouped = f
        .published(json!({"allClasses": false, "classIds": [f.class_a]}))
        .await;
    let list = w
        .get(&format!("/v1/forms/{grouped}/recipients"), &f.admin.cookie)
        .await;
    assert_eq!(list.body["total"], 2);

    // New arrivals are sent it when asked, and nobody is ever taken off.
    let late = uuid(2, 50);
    sqlx::query("insert into student (id, workspace_id, first_name, last_name, class_id) values ($1, $2, 'Late', 'Rao', $3)")
        .bind(&late).bind(A).bind(&f.class_a).execute(&w.owner).await.unwrap();
    let synced = w
        .post(
            &format!("/v1/forms/{grouped}/recipients/sync"),
            &f.author.cookie,
            &json!({}),
        )
        .await;
    assert_eq!(synced.body, json!({"added": 1}));
    assert_eq!(
        w.post(
            &format!("/v1/forms/{grouped}/recipients/sync"),
            &f.author.cookie,
            &json!({})
        )
        .await
        .body,
        json!({"added": 0})
    );
    let moved = f
        .put(
            &grouped,
            &f.author.cookie,
            json!({"allClasses": false, "classIds": [f.class_b]}),
        )
        .await;
    assert_eq!(moved.status, StatusCode::OK, "{:?}", moved.body);
    let list = w
        .get(&format!("/v1/forms/{grouped}/recipients"), &f.admin.cookie)
        .await;
    assert_eq!(
        list.body["counts"]["recipients"], 4,
        "{:?}",
        list.body["counts"]
    );

    // Not while a draft or closed.
    let draft = f.draft(json!({})).await;
    let early = w
        .post(
            &format!("/v1/forms/{draft}/recipients/sync"),
            &f.author.cookie,
            &json!({}),
        )
        .await;
    assert_eq!(
        (early.status, said(&early)),
        (StatusCode::CONFLICT, "Publish it first.")
    );
    f.publish(&draft).await;
    w.post(
        &format!("/v1/forms/{draft}/close"),
        &f.author.cookie,
        &json!({}),
    )
    .await;
    let closed = w
        .post(
            &format!("/v1/forms/{draft}/recipients/sync"),
            &f.author.cookie,
            &json!({}),
        )
        .await;
    assert_eq!(
        said(&closed),
        "It is closed. Open it again to send it to anyone new."
    );
}

async fn versions_and_the_state_of_a_form(f: &Fx) {
    let w = &f.world;
    let id = f.published(json!({})).await;
    let renamed =
        json!({"questions": [with(size(), &json!({"label": "Shirt size, please"})), note()]});
    f.put(&id, &f.author.cookie, renamed).await;
    let form = w.get(&format!("/v1/forms/{id}"), &f.author.cookie).await;
    assert_eq!(form.body["form"]["unpublishedChanges"], true);
    let portal = w
        .get(
            &format!("/v1/portal/forms/{id}/children/{}", f.a1),
            &f.mother,
        )
        .await;
    assert_eq!(
        portal.body["form"]["questions"][0]["label"], "Shirt size",
        "what went out is frozen"
    );
    assert_eq!(f.publish(&id).await.status, StatusCode::OK);
    let after = w.get(&format!("/v1/forms/{id}"), &f.author.cookie).await;
    assert_eq!(
        (
            after.body["form"]["version"].as_i64(),
            after.body["form"]["unpublishedChanges"].as_bool()
        ),
        (Some(2), Some(false))
    );
    assert_eq!(
        after.body["form"]["lockedQuestionIds"],
        json!(["size0001", "note0001"])
    );
    let portal = w
        .get(
            &format!("/v1/portal/forms/{id}/children/{}", f.a1),
            &f.mother,
        )
        .await;
    assert_eq!(
        portal.body["form"]["questions"][0]["label"],
        "Shirt size, please"
    );

    for (body, sentence) in [
        (
            json!({"kind": "survey"}),
            "A form that has gone out cannot become another kind.",
        ),
        (
            json!({"anonymous": true}),
            "A form that has gone out cannot change whether it is anonymous.",
        ),
        (
            json!({"questions": [question("size0001", "text", "Shirt size", "To order the right sizes", true)]}),
            "A question that has gone out cannot change what kind of answer it takes. Add a new question instead.",
        ),
    ] {
        let reply = f.put(&id, &f.author.cookie, body.clone()).await;
        assert_eq!(
            (reply.status, said(&reply)),
            (StatusCode::CONFLICT, sentence),
            "{body}"
        );
    }

    // Closing and opening again.
    let close = |who: &str| {
        let path = format!("/v1/forms/{id}/close");
        let who = who.to_owned();
        async move { w.post(&path, &who, &json!({})).await }
    };
    assert_eq!(
        close(&f.author.cookie).await.body["form"]["status"],
        "closed"
    );
    let twice = close(&f.author.cookie).await;
    assert_eq!(
        (twice.status, said(&twice)),
        (
            StatusCode::CONFLICT,
            "Only a form that is open can be closed."
        )
    );
    let reopen = |who: &str, id: &str| {
        let path = format!("/v1/forms/{id}/reopen");
        let who = who.to_owned();
        async move { w.post(&path, &who, &json!({})).await }
    };
    assert_eq!(
        reopen(&f.author.cookie, &id).await.body["form"]["status"],
        "open"
    );
    assert_eq!(
        said(&reopen(&f.author.cookie, &id).await),
        "It is already open."
    );
    let unsent = f.draft(json!({})).await;
    assert_eq!(
        said(&reopen(&f.author.cookie, &unsent).await),
        "Publish it first."
    );

    // It closes itself after the last day it takes answers.
    let timed = f.published(json!({})).await;
    let past = f
        .put(&timed, &f.author.cookie, json!({"closesOn": "2020-01-01"}))
        .await;
    assert_eq!(past.body["form"]["status"], "closed");
    let late = f.answer(&f.mother, &timed, &f.a1, answers(json!({}))).await;
    assert_eq!(
        (late.status, said(&late)),
        (StatusCode::CONFLICT, "This form is not taking answers.")
    );
    assert_eq!(
        said(&reopen(&f.author.cookie, &timed).await),
        "The last day it takes answers has passed. Choose a later day first."
    );
    let closed = w.get("/v1/forms?status=closed", &f.author.cookie).await;
    assert!(
        closed.body["forms"]
            .as_array()
            .unwrap()
            .iter()
            .any(|x| x["id"] == timed)
    );
    let open = w.get("/v1/forms?status=open", &f.author.cookie).await;
    assert!(
        !open.body["forms"]
            .as_array()
            .unwrap()
            .iter()
            .any(|x| x["id"] == timed)
    );
    assert_eq!(
        w.get("/v1/forms?status=nonsense", &f.author.cookie)
            .await
            .status,
        StatusCode::BAD_REQUEST
    );
    // Re-sending the questions with an unchanged form still counts as a change, as it always did.
    let unchanged = f
        .put(
            &id,
            &f.author.cookie,
            json!({"questions": [size(), note()]}),
        )
        .await;
    assert_eq!(unchanged.body["form"]["unpublishedChanges"], true);
}

async fn the_list_and_its_totals(f: &Fx) {
    let w = &f.world;
    let draft = f.draft(json!({"name": "Draft one"})).await;
    let open = f
        .published(json!({"name": "Open one", "kind": "survey"}))
        .await;
    let closed = f.published(json!({"name": "Closed one"})).await;
    f.author_closes(&closed).await;
    f.answer(&f.mother, &open, &f.a1, answers(json!({}))).await;
    let list = w.get("/v1/forms", &f.author.cookie).await;
    assert_eq!(list.status, StatusCode::OK, "{:?}", list.body);
    assert_eq!(
        list.body["counts"],
        json!({"draft": 1, "open": 1, "closed": 1, "waiting": 2, "answered": 1})
    );
    assert_eq!(list.body["total"], 3);
    let names = |reply: &Reply| -> Vec<String> {
        reply.body["forms"]
            .as_array()
            .unwrap()
            .iter()
            .map(|x| x["name"].as_str().unwrap().to_owned())
            .collect()
    };
    // The one changed last comes first.
    assert_eq!(names(&list)[0], "Closed one");
    for (query, expected) in [
        ("kind=survey", vec!["Open one"]),
        ("q=draft", vec!["Draft one"]),
        ("status=draft", vec!["Draft one"]),
        ("status=closed", vec!["Closed one"]),
        ("q=%25", vec![]),
        ("limit=1&offset=2", vec!["Draft one"]),
    ] {
        let got = w.get(&format!("/v1/forms?{query}"), &f.author.cookie).await;
        assert_eq!(names(&got), expected, "{query}");
    }
    // Someone else sees the sent ones and their totals, but not the draft.
    let other = w.get("/v1/forms", &f.other.cookie).await;
    assert_eq!(other.body["counts"]["draft"], 0);
    assert_eq!(other.body["total"], 2);
    assert!(!names(&other).contains(&"Draft one".to_owned()));
    assert_eq!(
        w.get(&format!("/v1/forms/{draft}"), &f.admin.cookie)
            .await
            .status,
        StatusCode::OK
    );
}

async fn who_reads_the_answers(f: &Fx) {
    let w = &f.world;
    let reviewer = uuid(4, 2);
    sqlx::query("update workspace_member set id = $2 where id = $1")
        .bind(&f.reviewer.member)
        .bind(&reviewer)
        .execute(&w.owner)
        .await
        .unwrap();
    let id = f.published(json!({"reviewerIds": [reviewer]})).await;
    assert_eq!(
        f.answer(&f.mother, &id, &f.a1, answers(json!({})))
            .await
            .status,
        StatusCode::OK
    );
    let seen = w.get(&format!("/v1/forms/{id}"), &f.other.cookie).await;
    assert_eq!(
        (
            seen.body["form"]["canManage"].as_bool(),
            seen.body["form"]["answered"].as_i64()
        ),
        (Some(false), Some(1))
    );
    assert_eq!(seen.body["form"]["reviewers"], json!([]));
    let outside = &f.other.cookie;
    for (method, path) in [
        ("GET", format!("/v1/forms/{id}/recipients")),
        ("GET", format!("/v1/forms/{id}/responses")),
        ("GET", format!("/v1/forms/{id}/summary")),
        ("GET", format!("/v1/forms/{id}/responses.csv")),
        ("POST", format!("/v1/forms/{id}/close")),
        ("POST", format!("/v1/forms/{id}/recipients/sync")),
    ] {
        let empty = json!({});
        let reply = w
            .call(
                method,
                &path,
                Some(outside),
                &[],
                (method == "POST").then_some(&empty),
            )
            .await;
        assert_eq!(reply.status, StatusCode::FORBIDDEN, "{method} {path}");
    }
    for who in [
        &f.author.cookie,
        &f.reviewer.cookie,
        &f.admin.cookie,
        &f.owner,
    ] {
        let reply = w.get(&format!("/v1/forms/{id}/responses"), who).await;
        assert_eq!(reply.body["total"], 1, "{:?}", reply.body);
    }
    // Only those who may delete forms erase.
    for who in [&f.reviewer.cookie, &f.author.cookie] {
        assert_eq!(
            w.post(&format!("/v1/forms/{id}/erase"), who, &json!({}))
                .await
                .status,
            StatusCode::FORBIDDEN
        );
    }
    assert_eq!(
        w.post(
            &format!("/v1/forms/{id}/erase"),
            &f.admin.cookie,
            &json!({})
        )
        .await
        .body,
        json!({"erased": 1})
    );
    assert_eq!(
        w.get(&format!("/v1/forms/{id}/responses"), &f.admin.cookie)
            .await
            .body["total"],
        0
    );
    assert_eq!(
        f.state_of(&id, &f.a1).await.as_deref(),
        Some("erased"),
        "she is not asked again"
    );
}

async fn another_institution(f: &Fx) {
    let w = &f.world;
    let id = f.published(json!({})).await;
    f.answer(&f.mother, &id, &f.a1, answers(json!({}))).await;
    for world in [w, &w.without_rls()] {
        let b = &f.owner_b;
        for (method, path) in [
            ("GET", format!("/v1/forms/{id}")),
            ("GET", format!("/v1/forms/{id}/responses")),
            ("GET", format!("/v1/forms/{id}/summary")),
            ("GET", format!("/v1/forms/{id}/recipients")),
            ("GET", format!("/v1/forms/{id}/responses.csv")),
            ("POST", format!("/v1/forms/{id}/close")),
            ("POST", format!("/v1/forms/{id}/publish")),
            ("POST", format!("/v1/forms/{id}/erase")),
            ("POST", format!("/v1/forms/{id}/recipients/sync")),
            ("DELETE", format!("/v1/forms/{id}")),
        ] {
            let empty = json!({});
            let reply = world
                .call(
                    method,
                    &path,
                    Some(b),
                    &[],
                    (method == "POST").then_some(&empty),
                )
                .await;
            assert_eq!(
                reply.status,
                StatusCode::NOT_FOUND,
                "{method} {path}: {:?}",
                reply.body
            );
        }
        let put = world
            .call(
                "PUT",
                &format!("/v1/forms/{id}"),
                Some(b),
                &[("content-type", "application/json")],
                Some(&json!({"name": "x"})),
            )
            .await;
        assert_eq!(put.status, StatusCode::NOT_FOUND);
        assert_eq!(world.get("/v1/forms", b).await.body["total"], 0);
    }
    assert_eq!(
        w.count("select count(*) from form_response").await,
        1,
        "nothing of A's was touched"
    );
}

async fn the_portal(f: &Fx) {
    let w = &f.world;
    let id = f.published(json!({})).await;
    let child_ids = |reply: &Reply| -> Vec<String> {
        reply.body["forms"]
            .as_array()
            .unwrap()
            .iter()
            .map(|x| x["personId"].as_str().unwrap().to_owned())
            .collect()
    };
    assert_eq!(
        child_ids(&w.get("/v1/portal/forms", &f.mother).await),
        [f.a1.as_str()]
    );
    assert_eq!(
        child_ids(&w.get("/v1/portal/forms", &f.other_parent).await),
        [f.a2.as_str()]
    );
    for (cookie, child) in [
        (&f.mother, &f.a2),
        (&f.other_parent, &f.a1),
        (&f.mother, &f.b1),
    ] {
        let got = w
            .get(&format!("/v1/portal/forms/{id}/children/{child}"), cookie)
            .await;
        assert_eq!(got.status, StatusCode::NOT_FOUND, "another family's child");
        assert_eq!(
            f.answer(cookie, &id, child, answers(json!({})))
                .await
                .status,
            StatusCode::NOT_FOUND
        );
        assert_eq!(
            w.post(
                &format!("/v1/portal/forms/{id}/children/{child}/withdraw"),
                cookie,
                &json!({})
            )
            .await
            .status,
            StatusCode::NOT_FOUND
        );
    }
    let draft = f.draft(json!({})).await;
    assert_eq!(
        w.get(
            &format!("/v1/portal/forms/{draft}/children/{}", f.a1),
            &f.mother
        )
        .await
        .status,
        StatusCode::NOT_FOUND
    );
    // Staff and parents each have their own door.
    assert_eq!(
        w.get("/v1/portal/forms", &f.admin.cookie).await.status,
        StatusCode::FORBIDDEN
    );
    assert_eq!(
        w.get("/v1/forms", &f.mother).await.status,
        StatusCode::FORBIDDEN
    );

    let saved = f
        .answer(
            &f.mother,
            &id,
            &f.a1,
            answers(json!({"note0001": "  Allergic  "})),
        )
        .await;
    assert_eq!(saved.status, StatusCode::OK, "{:?}", saved.body);
    let form = &saved.body["form"];
    assert_eq!(
        (
            form["state"].as_str(),
            form["answers"].clone(),
            form["canAnswer"].as_bool()
        ),
        (
            Some("answered"),
            json!({"size0001": "M", "note0001": "Allergic"}),
            Some(true)
        )
    );
    let list = w
        .get(&format!("/v1/forms/{id}/recipients"), &f.admin.cookie)
        .await;
    let row = list.body["recipients"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["person"]["id"] == f.a1)
        .unwrap();
    assert_eq!(
        (
            row["state"].as_str(),
            row["respondedByName"].as_str(),
            row["version"].as_i64()
        ),
        (Some("answered"), Some("Person mother"), Some(1))
    );
    let read = w
        .get(&format!("/v1/forms/{id}/responses"), &f.admin.cookie)
        .await;
    assert_eq!(read.body["responses"][0]["person"]["name"], "Asha Rao");
    // The other parent changes it while the form allows.
    let changed = f
        .answer(&f.father, &id, &f.a1, answers(json!({"size0001": "L"})))
        .await;
    assert_eq!(changed.body["form"]["answers"]["size0001"], "L");
    assert_eq!(
        w.get(&format!("/v1/forms/{id}/responses"), &f.admin.cookie)
            .await
            .body["total"],
        1
    );

    for (body, sentence) in [
        (json!({"answers": {}}), "Question 1: Answer this one."),
        (
            answers(json!({"size0001": "XL"})),
            "Question 1: Choose one of the choices.",
        ),
        (
            answers(json!({"secret": "x"})),
            "An answer came in for a question this form does not ask.",
        ),
        (json!({"answers": "nope"}), "Send the answers as a list."),
        (json!({}), "Send the answers as a list."),
    ] {
        let reply = f.answer(&f.other_parent, &id, &f.a2, body.clone()).await;
        assert_eq!(
            (reply.status, said(&reply)),
            (StatusCode::BAD_REQUEST, sentence),
            "{body}"
        );
    }
    assert_eq!(w.count("select count(*) from form_response").await, 1);

    // What waits comes before what was answered.
    let zoo = f.published(json!({"name": "Zoo trip"})).await;
    let art = f.published(json!({"name": "Art club"})).await;
    f.answer(&f.mother, &art, &f.a1, answers(json!({}))).await;
    let mine = w.get("/v1/portal/forms", &f.mother).await;
    let order: Vec<(String, String)> = mine.body["forms"]
        .as_array()
        .unwrap()
        .iter()
        .map(|x| {
            (
                x["formId"].as_str().unwrap().to_owned(),
                x["state"].as_str().unwrap().to_owned(),
            )
        })
        .collect();
    let first_answered = order.iter().position(|(_, s)| s == "answered").unwrap();
    assert!(
        order[..first_answered].iter().all(|(_, s)| s == "waiting"),
        "{order:?}"
    );
    assert!(
        order.contains(&(zoo.clone(), "waiting".into()))
            && order.contains(&(art.clone(), "answered".into()))
    );

    // A form that does not take changes holds the first answer.
    let fixed = f.published(json!({"allowChange": false})).await;
    f.answer(&f.mother, &fixed, &f.a1, answers(json!({}))).await;
    assert_eq!(
        w.get(
            &format!("/v1/portal/forms/{fixed}/children/{}", f.a1),
            &f.mother
        )
        .await
        .body["form"]["canAnswer"],
        false
    );
    let second = f.answer(&f.father, &fixed, &f.a1, answers(json!({}))).await;
    assert_eq!(
        (second.status, said(&second)),
        (
            StatusCode::CONFLICT,
            "Answers were sent, and this form does not take changes."
        )
    );
    // A closed form keeps what was answered and hides what was not.
    f.author_closes(&art).await;
    let after = w.get("/v1/portal/forms", &f.mother).await;
    assert!(
        after.body["forms"]
            .as_array()
            .unwrap()
            .iter()
            .any(|x| x["formId"] == art && x["state"] == "answered")
    );
    assert_eq!(
        child_ids(&w.get("/v1/portal/forms", &f.other_parent).await).len(),
        3
    );
    let none = w.get("/v1/portal/forms", &f.other_parent).await;
    assert!(
        !none.body["forms"]
            .as_array()
            .unwrap()
            .iter()
            .any(|x| x["formId"] == art)
    );
}

impl Fx {
    async fn author_closes(&self, id: &str) {
        let reply = self
            .world
            .post(
                &format!("/v1/forms/{id}/close"),
                &self.author.cookie,
                &json!({}),
            )
            .await;
        assert_eq!(reply.status, StatusCode::OK);
    }
}

async fn anonymous_forms(f: &Fx) {
    let w = &f.world;
    let id = f
        .published(json!({"anonymous": true, "allowChange": true}))
        .await;
    assert_eq!(
        w.get(&format!("/v1/forms/{id}"), &f.author.cookie)
            .await
            .body["form"]["allowChange"],
        false
    );
    let reply = f
        .answer(
            &f.mother,
            &id,
            &f.a1,
            answers(json!({"note0001": "Loved it"})),
        )
        .await;
    assert_eq!(reply.status, StatusCode::OK, "{:?}", reply.body);
    let row: (Option<String>, Option<String>, Option<String>, String) = sqlx::query_as(
        "select recipient_id, student_id, responded_by_user_id, responded_by_name from form_response where form_id = $1",
    ).bind(&id).fetch_one(&w.owner).await.unwrap();
    assert_eq!(row, (None, None, None, String::new()), "no link back");
    let list = w
        .get(&format!("/v1/forms/{id}/recipients"), &f.admin.cookie)
        .await;
    let who = list.body["recipients"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["person"]["id"] == f.a1)
        .unwrap();
    assert_eq!(
        (who["state"].as_str(), who["respondedByName"].as_str()),
        (Some("answered"), Some(""))
    );
    let read = w
        .get(&format!("/v1/forms/{id}/responses"), &f.admin.cookie)
        .await;
    assert_eq!(read.body["responses"][0]["person"], Value::Null);
    assert!(!read.body.to_string().contains(&f.a1));
    // Once for each child; a parent sees nothing of it afterwards.
    let again = f.answer(&f.father, &id, &f.a1, answers(json!({}))).await;
    assert_eq!(
        (again.status, said(&again)),
        (StatusCode::CONFLICT, "This has already been answered.")
    );
    let seen = w
        .get(
            &format!("/v1/portal/forms/{id}/children/{}", f.a1),
            &f.mother,
        )
        .await;
    assert_eq!(
        (
            seen.body["form"]["state"].as_str(),
            seen.body["form"]["canAnswer"].as_bool(),
            seen.body["form"]["answers"].clone()
        ),
        (Some("answered"), Some(false), json!({}))
    );
    assert_eq!(
        w.get(&format!("/v1/forms/{id}/summary"), &f.admin.cookie)
            .await
            .body["responses"],
        1
    );
    let csv = w
        .get(&format!("/v1/forms/{id}/responses.csv"), &f.admin.cookie)
        .await;
    assert_eq!(csv.status, StatusCode::OK);
}

async fn consent(f: &Fx) {
    let w = &f.world;
    let consent_form = |extra: Value| {
        f.published(with(
            json!({"kind": "consent", "consentText": CONSENT, "questions": [note()]}),
            &extra,
        ))
    };
    let id = consent_form(json!({})).await;
    assert_eq!(f.state_of(&id, &f.a1).await.as_deref(), Some("waiting"));
    let unsaid = f
        .answer(&f.mother, &id, &f.a1, json!({"answers": {}}))
        .await;
    assert_eq!(
        (unsaid.status, said(&unsaid)),
        (StatusCode::BAD_REQUEST, "Say whether you agree.")
    );
    let given = f
        .answer(
            &f.mother,
            &id,
            &f.a1,
            json!({"answers": {"note0001": "Photos only"}, "consent": true}),
        )
        .await;
    assert_eq!(given.status, StatusCode::OK, "{:?}", given.body);
    assert_eq!(
        (
            given.body["form"]["state"].as_str(),
            given.body["form"]["canWithdraw"].as_bool()
        ),
        (Some("given"), Some(true))
    );
    assert_eq!(
        f.state_of(&id, &f.a2).await.as_deref(),
        Some("waiting"),
        "each child has their own"
    );
    let declined = f
        .answer(
            &f.mother,
            &id,
            &f.a1,
            json!({"answers": {}, "consent": false}),
        )
        .await;
    assert_eq!(
        (
            declined.body["form"]["state"].as_str(),
            declined.body["form"]["canWithdraw"].as_bool()
        ),
        (Some("declined"), Some(false))
    );
    assert_eq!(
        w.get(&format!("/v1/forms/{id}/recipients"), &f.admin.cookie)
            .await
            .body["counts"]["declined"],
        1
    );

    // Taking it back erases what was answered under it, and works on a closed form.
    f.answer(
        &f.mother,
        &id,
        &f.a1,
        json!({"answers": {"note0001": "Photos only"}, "consent": true}),
    )
    .await;
    let back = w
        .post(
            &format!("/v1/portal/forms/{id}/children/{}/withdraw", f.a1),
            &f.father,
            &json!({}),
        )
        .await;
    assert_eq!(
        (
            back.body["form"]["state"].as_str(),
            back.body["form"]["answers"].clone()
        ),
        (Some("withdrawn"), json!({}))
    );
    let none = w
        .post(
            &format!("/v1/portal/forms/{id}/children/{}/withdraw", f.a1),
            &f.mother,
            &json!({}),
        )
        .await;
    assert_eq!(
        (none.status, said(&none)),
        (StatusCode::CONFLICT, "There is no consent to take back.")
    );
    f.answer(
        &f.mother,
        &id,
        &f.a1,
        json!({"answers": {}, "consent": true}),
    )
    .await;
    f.author_closes(&id).await;
    let closed = w
        .post(
            &format!("/v1/portal/forms/{id}/children/{}/withdraw", f.a1),
            &f.mother,
            &json!({}),
        )
        .await;
    assert_eq!(closed.body["form"]["state"], "withdrawn");

    // Asked for again when the words it was given under change.
    let renew = consent_form(json!({})).await;
    f.answer(
        &f.mother,
        &renew,
        &f.a1,
        json!({"answers": {}, "consent": true}),
    )
    .await;
    f.put(&renew, &f.author.cookie, json!({"retentionDays": 90}))
        .await;
    f.publish(&renew).await;
    assert_eq!(f.state_of(&renew, &f.a1).await.as_deref(), Some("given"));
    f.put(
        &renew,
        &f.author.cookie,
        json!({"consentText": format!("{CONSENT} It may also be shown to other schools.")}),
    )
    .await;
    f.publish(&renew).await;
    assert_eq!(f.state_of(&renew, &f.a1).await.as_deref(), Some("renew"));
    let asked = w
        .get(
            &format!("/v1/portal/forms/{renew}/children/{}", f.a1),
            &f.mother,
        )
        .await;
    assert_eq!(
        (
            asked.body["form"]["state"].as_str(),
            asked.body["form"]["canAnswer"].as_bool()
        ),
        (Some("renew"), Some(true))
    );
    f.answer(
        &f.mother,
        &renew,
        &f.a1,
        json!({"answers": {}, "consent": true}),
    )
    .await;
    assert_eq!(f.state_of(&renew, &f.a1).await.as_deref(), Some("given"));

    // A form that is not a consent form can still ask, and then must be agreed to.
    let gate = f.published(json!({"consentText": CONSENT})).await;
    let silent = f.answer(&f.mother, &gate, &f.a1, answers(json!({}))).await;
    assert_eq!(said(&silent), "Say whether you agree.");
    let refused = f
        .answer(
            &f.mother,
            &gate,
            &f.a1,
            json!({"answers": {"size0001": "M"}, "consent": false}),
        )
        .await;
    assert_eq!(
        said(&refused),
        "This form can only be sent if you agree to what it says. Leave it unanswered if you do not."
    );
    let sent = f
        .answer(
            &f.mother,
            &gate,
            &f.a1,
            json!({"answers": {"size0001": "M"}, "consent": true}),
        )
        .await;
    assert_eq!(
        (
            sent.body["form"]["state"].as_str(),
            sent.body["form"]["consent"].as_str()
        ),
        (Some("given"), Some("given"))
    );
}

async fn retention(f: &Fx) {
    let w = &f.world;
    let id = f.published(json!({"retentionDays": 30})).await;
    f.answer(&f.mother, &id, &f.a1, answers(json!({}))).await;
    let days: f64 = sqlx::query_scalar("select (extract(epoch from (expires_at - submitted_at)) / 86400)::float8 from form_response where form_id = $1")
        .bind(&id).fetch_one(&w.owner).await.unwrap();
    assert_eq!(days.round(), 30.0);
    sqlx::query("update form_response set expires_at = (now() at time zone 'utc') - interval '1 second' where form_id = $1")
        .bind(&id).execute(&w.owner).await.unwrap();
    assert_eq!(
        w.get(&format!("/v1/forms/{id}/responses"), &f.admin.cookie)
            .await
            .body["total"],
        0,
        "erased before anyone can read them"
    );
    assert_eq!(f.state_of(&id, &f.a1).await.as_deref(), Some("erased"));
    assert_eq!(
        w.get(
            &format!("/v1/portal/forms/{id}/children/{}", f.a1),
            &f.mother
        )
        .await
        .body["form"]["canAnswer"],
        true
    );
    f.answer(&f.mother, &id, &f.a1, answers(json!({}))).await;
    assert_eq!(f.state_of(&id, &f.a1).await.as_deref(), Some("answered"));

    // A shorter time reaches the answers already given.
    let longer = f.published(json!({"retentionDays": 365})).await;
    f.answer(&f.mother, &longer, &f.a1, answers(json!({})))
        .await;
    f.put(&longer, &f.author.cookie, json!({"retentionDays": 7}))
        .await;
    let days: f64 = sqlx::query_scalar("select (extract(epoch from (expires_at - submitted_at)) / 86400)::float8 from form_response where form_id = $1")
        .bind(&longer).fetch_one(&w.owner).await.unwrap();
    assert_eq!(days.round(), 7.0);
    // Changing an answer starts the time again.
    let renew = f.published(json!({"retentionDays": 10})).await;
    f.answer(&f.mother, &renew, &f.a1, answers(json!({}))).await;
    sqlx::query("update form_response set expires_at = (now() at time zone 'utc') + interval '1 second' where form_id = $1")
        .bind(&renew).execute(&w.owner).await.unwrap();
    f.answer(&f.mother, &renew, &f.a1, answers(json!({"size0001": "L"})))
        .await;
    let left: f64 = sqlx::query_scalar("select (extract(epoch from (expires_at - (now() at time zone 'utc'))) / 86400)::float8 from form_response where form_id = $1")
        .bind(&renew).fetch_one(&w.owner).await.unwrap();
    assert!(left > 9.0, "{left}");
}

async fn removing(f: &Fx) {
    let w = &f.world;
    let id = f.published(json!({})).await;
    assert_eq!(
        w.delete(&format!("/v1/forms/{id}"), &f.author.cookie)
            .await
            .status,
        StatusCode::NO_CONTENT
    );
    assert_eq!(
        w.get(&format!("/v1/forms/{id}"), &f.admin.cookie)
            .await
            .status,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        w.count(&format!(
            "select count(*) from form_recipient where form_id = '{id}'"
        ))
        .await,
        0
    );
    let answered = f.published(json!({})).await;
    f.answer(&f.mother, &answered, &f.a1, answers(json!({})))
        .await;
    let refused = w
        .delete(&format!("/v1/forms/{answered}"), &f.author.cookie)
        .await;
    assert_eq!(
        (refused.status, said(&refused)),
        (
            StatusCode::CONFLICT,
            "Answers have been given to it. Close it instead, or ask someone who may delete forms."
        )
    );
    assert_eq!(
        w.delete(&format!("/v1/forms/{answered}"), &f.admin.cookie)
            .await
            .status,
        StatusCode::NO_CONTENT
    );
    assert_eq!(w.count("select count(*) from form_response").await, 0);
    // A child who is deleted takes their answers along.
    let third = f.published(json!({})).await;
    f.answer(&f.mother, &third, &f.a1, answers(json!({}))).await;
    sqlx::query("delete from student where id = $1")
        .bind(&f.a1)
        .execute(&w.owner)
        .await
        .unwrap();
    assert_eq!(
        w.get(&format!("/v1/forms/{third}/responses"), &f.admin.cookie)
            .await
            .body["total"],
        0
    );
}

async fn totals_and_the_file(f: &Fx) {
    let w = &f.world;
    let id = f.published(json!({})).await;
    f.answer(
        &f.mother,
        &id,
        &f.a1,
        answers(json!({"note0001": "=HYPERLINK(\"http://example.test\",\"click\"), \"quoted\""})),
    )
    .await;
    f.answer(&f.other_parent, &id, &f.a2, answers(json!({})))
        .await;
    let summary = w
        .get(&format!("/v1/forms/{id}/summary"), &f.admin.cookie)
        .await;
    assert_eq!(summary.body["responses"], 2);
    assert_eq!(
        summary.body["questions"][0]["choices"],
        json!([{"option": "S", "count": 0}, {"option": "M", "count": 2}, {"option": "L", "count": 0}])
    );
    assert_eq!(summary.body["questions"][1]["answered"], 1);
    let csv = w
        .call(
            "GET",
            &format!("/v1/forms/{id}/responses.csv"),
            Some(&f.admin.cookie),
            &[],
            None,
        )
        .await;
    assert_eq!(csv.status, StatusCode::OK);
    assert_eq!(csv.headers["content-type"], "text/csv; charset=utf-8");
    assert_eq!(
        csv.headers["cache-control"], "no-store",
        "the legacy said private, no-store"
    );
    assert!(
        csv.headers["content-disposition"]
            .to_str()
            .unwrap()
            .starts_with("attachment; filename=\"trip-answers.csv\"")
    );
    // The helper parses JSON; the file is text, so read it from the database's point of view.
    let lines = w
        .csv(&format!("/v1/forms/{id}/responses.csv"), &f.admin.cookie)
        .await;
    let mut lines = lines.split("\r\n");
    assert_eq!(
        lines.next().unwrap(),
        "Name,Number,Group,Answered by,Consent,Answered on,Version,Shirt size,Anything we should know?"
    );
    let body: Vec<&str> = lines.collect();
    assert!(
        body.iter().any(|l| l.contains("Asha Rao")
            && l.contains(
                "\"'=HYPERLINK(\"\"http://example.test\"\",\"\"click\"\"), \"\"quoted\"\"\""
            )),
        "{body:?}"
    );

    // A question is followed across versions.
    let versions = f.published(json!({})).await;
    f.answer(
        &f.mother,
        &versions,
        &f.a1,
        answers(json!({"size0001": "S"})),
    )
    .await;
    f.put(
        &versions,
        &f.author.cookie,
        json!({"questions": [with(size(), &json!({"options": ["S", "M", "L", "XL"]}))]}),
    )
    .await;
    f.publish(&versions).await;
    f.answer(
        &f.other_parent,
        &versions,
        &f.a2,
        answers(json!({"size0001": "XL"})),
    )
    .await;
    let read = w
        .get(&format!("/v1/forms/{versions}/responses"), &f.admin.cookie)
        .await;
    let mut seen: Vec<i64> = read.body["responses"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r["version"].as_i64().unwrap())
        .collect();
    seen.sort_unstable();
    assert_eq!(seen, [1, 2]);
    let asked: Vec<&str> = read.body["questions"]
        .as_array()
        .unwrap()
        .iter()
        .map(|q| q["id"].as_str().unwrap())
        .collect();
    assert_eq!(
        asked,
        ["size0001", "note0001"],
        "a dropped question can still be read against"
    );
    let sum = w
        .get(&format!("/v1/forms/{versions}/summary"), &f.admin.cookie)
        .await;
    assert_eq!(
        sum.body["questions"][0]["choices"][3],
        json!({"option": "XL", "count": 1})
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn forms_end_to_end() {
    let server = TempPostgres::start()
        .await
        .expect("start the throwaway PostgreSQL");
    macro_rules! case {
        ($name:ident) => {{
            let f = fixture(&server).await;
            $name(&f).await;
        }};
    }
    case!(writing_a_form);
    case!(publishing_needs_reasons);
    case!(sending);
    case!(versions_and_the_state_of_a_form);
    case!(the_list_and_its_totals);
    case!(who_reads_the_answers);
    case!(another_institution);
    case!(the_portal);
    case!(anonymous_forms);
    case!(consent);
    case!(retention);
    case!(removing);
    case!(totals_and_the_file);
}
