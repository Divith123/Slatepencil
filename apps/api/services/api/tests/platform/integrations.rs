//! Keys, webhooks and the `OneRoster` roster end to end: the real router and SQL on a private
//! PostgreSQL, as the unprivileged role, with a receiver of our own on this machine for the one
//! webhook a request sends itself. Each case mirrors something `integrations-keys.e2e-spec.ts` or
//! `integrations-webhooks.e2e-spec.ts` promises: a key is shown once and kept as a hash, a revoked
//! key stops at once, a webhook's secret is kept sealed, and everything done is on the record.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::too_many_lines
)]

#[path = "../support/mod.rs"]
mod support;

use std::sync::{Arc, Mutex};

use domain_operations::{
    integrations::api_keys::hash_key,
    webhooks::{secret_box::open, signing::verifies},
};
use http::StatusCode;
use persistence::testing::TempPostgres;
use serde_json::{Value, json};
use support::{Reply, SECRET, World};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::TcpListener,
};

const A: &str = "w-aaaaaaaa";
const B: &str = "w-bbbbbbbb";
const RLS: [&str; 1] = [include_str!(
    "../../../../crates/persistence/rls/parts/platform/integrations.sql"
)];
const ROSTER: &str = "/ims/oneroster/rostering/v1p2";

struct Fx {
    world: World,
    admin: String,
    admin_member: String,
    teacher: String,
    guardian: String,
    owner_b: String,
    owner_b_member: String,
}

async fn fixture(server: &TempPostgres) -> Fx {
    let world = World::new(server).await;
    for part in RLS {
        sqlx::raw_sql(part).execute(&world.owner).await.unwrap();
    }
    let (founder_a, _) = world.person("founder-a").await;
    let (founder_b, owner_b) = world.person("founder-b").await;
    world.workspace(A, &founder_a).await;
    world.workspace(B, &founder_b).await;
    let owner_b_member = world.member(B, &founder_b, "owner").await;
    let (admin_member, admin) = world.staff_member(A, "admin", "admin").await;
    let (_, teacher) = world.staff_member(A, "teacher", "teacher").await;
    let (_, guardian) = world.staff_member(A, "guardian", "guardian").await;
    Fx {
        world,
        admin,
        admin_member,
        teacher,
        guardian,
        owner_b,
        owner_b_member,
    }
}

async fn count(f: &Fx, sql: &str) -> i64 {
    f.world.count(sql).await
}

fn said(reply: &Reply) -> &str {
    reply.body["detail"].as_str().unwrap_or_default()
}

async fn make_key(f: &Fx, scopes: &[&str]) -> (String, String) {
    let made = f
        .world
        .post(
            "/v1/integrations/clients",
            &f.admin,
            &json!({"name": "Sync", "scopes": scopes}),
        )
        .await;
    assert_eq!(made.status, StatusCode::CREATED, "{}", made.body);
    (
        made.body["client"]["id"].as_str().unwrap().to_owned(),
        made.body["key"].as_str().unwrap().to_owned(),
    )
}

async fn with_key(f: &Fx, path: &str, key: &str) -> Reply {
    f.world
        .call(
            "GET",
            path,
            None,
            &[("authorization", &format!("Bearer {key}"))],
            None,
        )
        .await
}

async fn who_may_manage(f: &Fx) {
    let w = &f.world;
    let id = "3f2c1a9e-0000-4000-8000-000000000001";
    for (method, path) in [
        ("GET", "/v1/integrations/overview".to_owned()),
        ("GET", "/v1/integrations/clients".to_owned()),
        ("POST", "/v1/integrations/clients".to_owned()),
        ("GET", "/v1/integrations/webhooks".to_owned()),
        ("POST", "/v1/integrations/webhooks".to_owned()),
        ("GET", "/v1/integrations/audit".to_owned()),
        ("PATCH", format!("/v1/integrations/clients/{id}")),
        ("DELETE", format!("/v1/integrations/webhooks/{id}")),
        ("POST", format!("/v1/integrations/webhooks/{id}/test")),
    ] {
        for cookie in [&f.teacher, &f.guardian] {
            let reply = w
                .call(
                    method,
                    &path,
                    Some(cookie),
                    &[("content-type", "application/json")],
                    Some(&json!({})),
                )
                .await;
            assert_eq!(reply.status, StatusCode::FORBIDDEN, "{method} {path}");
        }
        let reply = w
            .call(
                method,
                &path,
                None,
                &[("content-type", "application/json")],
                Some(&json!({})),
            )
            .await;
        assert_eq!(reply.status, StatusCode::UNAUTHORIZED, "{method} {path}");
    }
    assert_eq!(
        w.get("/v1/integrations/overview", &f.admin).await.status,
        StatusCode::OK
    );
}

async fn keys(f: &Fx) {
    let w = &f.world;
    let made = w
        .post("/v1/integrations/clients", &f.admin, &json!({"name": "  Library sync ", "description": "reads", "scopes": ["students.read", "org.read"]}))
        .await;
    assert_eq!(made.status, StatusCode::CREATED);
    let key = made.body["key"].as_str().unwrap().to_owned();
    assert!(key.starts_with("slp_") && key.len() > 40);
    let client = &made.body["client"];
    assert_eq!(
        (
            client["name"].clone(),
            client["status"].clone(),
            client["keyPrefix"].clone()
        ),
        (json!("Library sync"), json!("active"), json!(&key[..10]))
    );
    assert_eq!(
        client["owner"]["id"], f.admin_member,
        "the maker owns it unless someone else is named"
    );
    // Shown once and kept as a hash: nothing of it can be read back.
    assert!(
        !w.get("/v1/integrations/clients", &f.admin)
            .await
            .body
            .to_string()
            .contains(&key)
    );
    let stored: (String, String) =
        sqlx::query_as("select key_hash, key_prefix from integration_client")
            .fetch_one(&w.owner)
            .await
            .unwrap();
    assert_eq!(stored, (hash_key(&key), key[..10].to_owned()));
    let id = client["id"].as_str().unwrap();
    for (body, why) in [
        (
            json!({"scopes": ["org.read"]}),
            "Give the key a name, such as the system that will use it.",
        ),
        (json!({"name": "x"}), "Choose what the key may read."),
        (
            json!({"name": "x", "scopes": ["org.read", "org.read"]}),
            "The same thing to read is chosen twice.",
        ),
        (
            json!({"name": "x", "scopes": ["bogus"]}),
            "One of those things to read does not exist.",
        ),
        (
            json!({"name": "x", "scopes": ["org.read"], "expiresOn": "2020-01-01"}),
            "Choose today or a later day for the key to end.",
        ),
        (
            json!({"name": "x", "scopes": ["org.read"], "expiresOn": "2999-01-01"}),
            "A key can last two years at the most. Rotate it before then.",
        ),
        (
            json!({"name": "x", "scopes": ["org.read"], "expiresOn": format!("{}-02-30", time::OffsetDateTime::now_utc().year() + 1)}),
            "Choose the last day the key works.",
        ),
        (
            json!({"name": "x", "scopes": ["org.read"], "ownerId": f.owner_b_member}),
            "Choose someone from the team to own it.",
        ),
    ] {
        let reply = w.post("/v1/integrations/clients", &f.admin, &body).await;
        assert_eq!(
            (reply.status, said(&reply)),
            (StatusCode::BAD_REQUEST, why),
            "{body}"
        );
    }
    // Changing it records what changed; changing nothing records nothing.
    let patch = |body: Value| async move {
        w.patch(&format!("/v1/integrations/clients/{id}"), &f.admin, &body)
            .await
    };
    let changed = patch(json!({"name": "Library", "scopes": ["classes.read"]})).await;
    assert_eq!(
        (changed.status, changed.body["client"]["name"].clone()),
        (StatusCode::OK, json!("Library"))
    );
    let same = patch(json!({"name": "Library"})).await;
    assert_eq!(same.status, StatusCode::OK);
    let audit = w.get("/v1/integrations/audit", &f.admin).await;
    let actions: Vec<&str> = audit.body["entries"]
        .as_array()
        .unwrap()
        .iter()
        .map(|e| e["action"].as_str().unwrap())
        .collect();
    assert_eq!(actions, ["key.updated", "key.created"]);
    assert_eq!(
        audit.body["entries"][0]["detail"],
        "Changed name, what it may read."
    );
    assert_eq!(
        audit.body["entries"][1]["detail"],
        "Can read: students.read, org.read."
    );
    assert_eq!(audit.body["entries"][0]["actorName"], "Person admin");
    // Another institution finds nothing.
    assert_eq!(
        w.patch(
            &format!("/v1/integrations/clients/{id}"),
            &f.owner_b,
            &json!({"name": "Mine"})
        )
        .await
        .status,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        w.post(
            &format!("/v1/integrations/clients/{id}/revoke"),
            &f.owner_b,
            &json!({})
        )
        .await
        .status,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        w.get("/v1/integrations/clients", &f.owner_b).await.body["clients"]
            .as_array()
            .unwrap()
            .len(),
        0
    );
}

async fn replacing_and_ending_a_key(f: &Fx) {
    let w = &f.world;
    let (id, old) = make_key(f, &["org.read"]).await;
    assert_eq!(
        with_key(f, &format!("{ROSTER}/orgs"), &old).await.status,
        StatusCode::OK
    );
    let rotated = w
        .post(
            &format!("/v1/integrations/clients/{id}/rotate"),
            &f.admin,
            &json!({}),
        )
        .await;
    assert_eq!(rotated.status, StatusCode::OK, "{}", rotated.body);
    let new = rotated.body["key"].as_str().unwrap().to_owned();
    assert_ne!(new, old);
    assert!(rotated.body["client"]["previousKeyUntil"].is_string());
    for key in [&old, &new] {
        assert_eq!(
            with_key(f, &format!("{ROSTER}/orgs"), key).await.status,
            StatusCode::OK,
            "both work for a day"
        );
    }
    // Rotating again replaces the grace; revoking ends everything at once.
    let revoked = w
        .post(
            &format!("/v1/integrations/clients/{id}/revoke"),
            &f.admin,
            &json!({}),
        )
        .await;
    assert_eq!(
        (revoked.status, revoked.body["client"]["status"].clone()),
        (StatusCode::OK, json!("revoked"))
    );
    assert_eq!(revoked.body["client"]["previousKeyUntil"], Value::Null);
    for (key, why) in [
        (&new, "That key was revoked."),
        (&old, "That key is not valid."),
    ] {
        let reply = with_key(f, &format!("{ROSTER}/orgs"), key).await;
        assert_eq!(
            (
                reply.status,
                reply.body["imsx_description"].as_str().unwrap()
            ),
            (StatusCode::UNAUTHORIZED, why)
        );
    }
    let again = w
        .post(
            &format!("/v1/integrations/clients/{id}/revoke"),
            &f.admin,
            &json!({}),
        )
        .await;
    assert_eq!(
        again.status,
        StatusCode::OK,
        "revoking a revoked key changes nothing"
    );
    assert_eq!(
        count(
            f,
            "select count(*) from integration_audit where action = 'key.revoked'"
        )
        .await,
        1
    );
    let rotate = w
        .post(
            &format!("/v1/integrations/clients/{id}/rotate"),
            &f.admin,
            &json!({}),
        )
        .await;
    assert_eq!(
        (rotate.status, said(&rotate)),
        (
            StatusCode::CONFLICT,
            "That key was revoked. Make a new one."
        )
    );
    let patch = w
        .patch(
            &format!("/v1/integrations/clients/{id}"),
            &f.admin,
            &json!({"name": "x"}),
        )
        .await;
    assert_eq!(
        (patch.status, said(&patch)),
        (
            StatusCode::CONFLICT,
            "That key was revoked, so it cannot change."
        )
    );
    // A key past its last day stops, and cannot be rotated without a new last day.
    let (id2, key2) = make_key(f, &["org.read"]).await;
    sqlx::query("update integration_client set expires_on = current_date - 3 where id = $1")
        .bind(&id2)
        .execute(&w.owner)
        .await
        .unwrap();
    let reply = with_key(f, &format!("{ROSTER}/orgs"), &key2).await;
    assert_eq!(
        (reply.status, reply.body["imsx_description"].clone()),
        (StatusCode::UNAUTHORIZED, json!("That key has expired."))
    );
    let rotate = w
        .post(
            &format!("/v1/integrations/clients/{id2}/rotate"),
            &f.admin,
            &json!({}),
        )
        .await;
    assert_eq!(
        (rotate.status, said(&rotate)),
        (
            StatusCode::BAD_REQUEST,
            "That key is past its last day. Choose a new last day."
        )
    );
    let renewed = w
        .post(
            &format!("/v1/integrations/clients/{id2}/rotate"),
            &f.admin,
            &json!({"expiresOn": null}),
        )
        .await;
    assert_eq!(renewed.status, StatusCode::OK, "{}", renewed.body);
    assert_eq!(renewed.body["client"]["expiresOn"], Value::Null);
}

async fn at_most_twenty_keys(f: &Fx) {
    let body = json!({"name": "Sync", "scopes": ["org.read"]});
    let replies = support::join_all(24, |_| {
        f.world.post("/v1/integrations/clients", &f.admin, &body)
    })
    .await;
    let made = replies
        .iter()
        .filter(|r| r.status == StatusCode::CREATED)
        .count();
    assert_eq!(
        made,
        20,
        "{:?}",
        replies.iter().map(|r| r.status).collect::<Vec<_>>()
    );
    let refused = replies
        .iter()
        .find(|r| r.status == StatusCode::CONFLICT)
        .unwrap();
    assert_eq!(
        said(refused),
        "There are already 20 keys. Revoke one that is no longer used."
    );
    assert_eq!(
        count(f, "select count(*) from integration_client").await,
        20
    );
    // A revoked key frees its place.
    let id = replies
        .iter()
        .find(|r| r.status == StatusCode::CREATED)
        .unwrap()
        .body["client"]["id"]
        .as_str()
        .unwrap()
        .to_owned();
    f.world
        .post(
            &format!("/v1/integrations/clients/{id}/revoke"),
            &f.admin,
            &json!({}),
        )
        .await;
    assert_eq!(
        f.world
            .post("/v1/integrations/clients", &f.admin, &body)
            .await
            .status,
        StatusCode::CREATED
    );
}

async fn the_roster(f: &Fx) {
    let w = &f.world;
    for n in 1..=3 {
        w.student(A, n).await;
    }
    w.student(B, 90).await;
    let first = "00000000-0000-4000-8000-000000000001";
    sqlx::raw_sql(
        "insert into guardian (id, student_id, name, relation, phone, email) values ('g1', '00000000-0000-4000-8000-000000000001', 'Rita Kumar Rao', 'mother', '9876543210', 'rita@x.test');
         insert into staff_member (id, workspace_id, first_name, last_name, category, employee_id) values ('t1', 'w-aaaaaaaa', 'Tina', 'Teach', 'teaching', 'E-1'), ('o1', 'w-aaaaaaaa', 'Olive', 'Office', 'office', 'E-2');
         insert into academic_year (id, workspace_id, name, start_date, end_date) values ('y1', 'w-aaaaaaaa', '2026-27', '2026-04-01', '2027-03-31');
         insert into academic_period (id, academic_year_id, name, type, start_date, end_date) values ('p1', 'y1', 'Term 1', 'trimester', '2026-04-01', '2026-08-31');",
    )
    .execute(&w.owner)
    .await
    .unwrap();
    let (_, all) = make_key(
        f,
        &[
            "students.read",
            "guardians.read",
            "staff.read",
            "classes.read",
            "org.read",
        ],
    )
    .await;
    let (_, students_only) = make_key(f, &["students.read"]).await;
    let (_, org_only) = make_key(f, &["org.read"]).await;

    // Errors are in the standard's own form.
    let none = w
        .call("GET", &format!("{ROSTER}/students"), None, &[], None)
        .await;
    assert_eq!(none.status, StatusCode::UNAUTHORIZED);
    assert_eq!(none.body["imsx_codeMajor"], "failure");
    assert_eq!(
        none.body["imsx_CodeMinor"]["imsx_codeMinorField"][0]["imsx_codeMinorFieldValue"],
        "unauthorisedrequest"
    );
    assert_eq!(
        none.body["imsx_description"],
        "Send the key as Authorization: Bearer <key>."
    );
    assert_eq!(
        with_key(f, &format!("{ROSTER}/students"), "slp_nope")
            .await
            .body["imsx_description"],
        "That key is not valid."
    );
    let forbidden = with_key(f, &format!("{ROSTER}/students"), &org_only).await;
    assert_eq!(
        (
            forbidden.status,
            forbidden.body["imsx_CodeMinor"]["imsx_codeMinorField"][0]["imsx_codeMinorFieldValue"]
                .clone()
        ),
        (StatusCode::FORBIDDEN, json!("forbidden"))
    );
    // A session is no key.
    assert_eq!(
        w.get(&format!("{ROSTER}/students"), &f.admin).await.status,
        StatusCode::UNAUTHORIZED
    );

    // Students, only this institution's, paged with a total and a link to the next page.
    let page = with_key(f, &format!("{ROSTER}/students?limit=2"), &students_only).await;
    assert_eq!(page.status, StatusCode::OK, "{}", page.body);
    assert_eq!(page.body["users"].as_array().unwrap().len(), 2);
    assert_eq!(page.headers["x-total-count"], "3");
    assert!(
        page.headers["link"].to_str().unwrap().contains("offset=2")
            && page.headers["link"]
                .to_str()
                .unwrap()
                .ends_with("rel=\"next\"")
    );
    let user = &page.body["users"][0];
    assert_eq!(
        (
            user["role"].clone(),
            user["status"].clone(),
            user["orgs"][0]["sourcedId"].clone()
        ),
        (json!("student"), json!("active"), json!(A))
    );
    let last = with_key(
        f,
        &format!("{ROSTER}/students?limit=2&offset=2"),
        &students_only,
    )
    .await;
    assert_eq!(
        (
            last.body["users"].as_array().unwrap().len(),
            last.headers.get("link").is_none()
        ),
        (1, true)
    );
    // `users` lists only the kinds of people the key was given.
    let people = with_key(f, &format!("{ROSTER}/users?limit=1000"), &all).await;
    assert_eq!(people.headers["x-total-count"], "6");
    let limited = with_key(f, &format!("{ROSTER}/users"), &students_only).await;
    assert_eq!(limited.headers["x-total-count"], "3");
    let teachers = with_key(f, &format!("{ROSTER}/teachers"), &all).await;
    assert_eq!(teachers.body["users"].as_array().unwrap().len(), 1);
    assert_eq!(teachers.body["users"][0]["role"], "teacher");
    assert_eq!(
        with_key(f, &format!("{ROSTER}/teachers"), &students_only)
            .await
            .status,
        StatusCode::FORBIDDEN
    );
    // One record by its sourcedId; another institution's id is nothing.
    let one = with_key(f, &format!("{ROSTER}/users/{first}"), &students_only).await;
    assert_eq!(one.body["user"]["sourcedId"], first);
    let guardian = with_key(f, &format!("{ROSTER}/users/g1"), &all).await;
    assert_eq!(
        (
            guardian.body["user"]["givenName"].clone(),
            guardian.body["user"]["familyName"].clone()
        ),
        (json!("Rita Kumar"), json!("Rao"))
    );
    assert_eq!(guardian.body["user"]["agents"][0]["sourcedId"], first);
    let other = with_key(
        f,
        &format!("{ROSTER}/users/00000000-0000-4000-8000-000000000090"),
        &all,
    )
    .await;
    assert_eq!(
        (other.status, other.body["imsx_description"].clone()),
        (
            StatusCode::NOT_FOUND,
            json!("There is nothing with that sourcedId.")
        )
    );
    let sessions = with_key(f, &format!("{ROSTER}/academicSessions"), &all).await;
    assert_eq!(
        sessions.body["academicSessions"].as_array().unwrap().len(),
        2
    );
    assert_eq!(sessions.body["academicSessions"][1]["type"], "term");
    assert_eq!(
        with_key(f, &format!("{ROSTER}/academicSessions/p1"), &all)
            .await
            .body["academicSession"]["parent"]["sourcedId"],
        "y1"
    );
    let orgs = with_key(f, &format!("{ROSTER}/orgs/{A}"), &all).await;
    assert_eq!(orgs.body["org"]["type"], "school");
    assert_eq!(
        with_key(f, &format!("{ROSTER}/orgs/{B}"), &all)
            .await
            .status,
        StatusCode::NOT_FOUND
    );
    let enrolments = with_key(f, &format!("{ROSTER}/enrollments"), &all).await;
    assert_eq!(enrolments.body["enrollments"].as_array().unwrap().len(), 3);
    let enrolment = enrolments.body["enrollments"][0]["sourcedId"]
        .as_str()
        .unwrap();
    assert_eq!(
        with_key(f, &format!("{ROSTER}/enrollments/{enrolment}"), &all)
            .await
            .status,
        StatusCode::OK
    );
    // The filter answers the two a sync needs; anything else is refused by name.
    sqlx::query("update student set status = 'former' where id = $1")
        .bind(first)
        .execute(&w.owner)
        .await
        .unwrap();
    let active = with_key(
        f,
        &format!("{ROSTER}/students?filter=status%3D%27active%27"),
        &students_only,
    )
    .await;
    assert_eq!(active.headers["x-total-count"], "2");
    let gone = with_key(
        f,
        &format!("{ROSTER}/students?filter=status%21%3D%27active%27"),
        &students_only,
    )
    .await;
    assert_eq!(
        (
            gone.body["users"][0]["status"].clone(),
            gone.headers["x-total-count"].to_str().unwrap()
        ),
        (json!("tobedeleted"), "1")
    );
    let future = with_key(
        f,
        &format!("{ROSTER}/students?filter=dateLastModified%3E%272999-01-01%27"),
        &students_only,
    )
    .await;
    assert_eq!(future.headers["x-total-count"], "0");
    let bad = with_key(
        f,
        &format!("{ROSTER}/students?filter=name%3D%27x%27"),
        &students_only,
    )
    .await;
    assert_eq!(
        (bad.status, bad.body["imsx_description"].clone()),
        (
            StatusCode::BAD_REQUEST,
            json!(
                "This API can filter only by dateLastModified and status. \"name='x'\" is neither."
            )
        )
    );
    let bad_page = with_key(f, &format!("{ROSTER}/students?limit=0"), &students_only).await;
    assert_eq!(
        (bad_page.status, bad_page.body["imsx_description"].clone()),
        (StatusCode::BAD_REQUEST, json!("limit must be at least 1."))
    );
    // Using the key is marked, once a minute; a key refused for its scope was not used.
    assert_eq!(
        count(
            f,
            "select count(*) from integration_client where last_used_at is not null"
        )
        .await,
        2
    );
    // Without row-level security the application still reads only its key's institution.
    let owner = f.world.without_rls();
    let reply = owner
        .call(
            "GET",
            &format!("{ROSTER}/students"),
            None,
            &[("authorization", &format!("Bearer {students_only}"))],
            None,
        )
        .await;
    assert_eq!(reply.headers["x-total-count"], "3");
}

fn webhook(name: &str, url: &str) -> Value {
    json!({"name": name, "url": url, "events": ["student.created", "payment.recorded"]})
}

async fn webhooks(f: &Fx) {
    let w = &f.world;
    let made = w
        .post(
            "/v1/integrations/webhooks",
            &f.admin,
            &webhook("CRM", "https://example.com/hooks"),
        )
        .await;
    assert_eq!(made.status, StatusCode::CREATED, "{}", made.body);
    let secret = made.body["secret"].as_str().unwrap().to_owned();
    assert!(secret.starts_with("whsec_"));
    assert_eq!(
        made.body["webhook"]["secretHint"],
        secret[secret.len() - 4..]
    );
    let (sealed, hint): (String, String) =
        sqlx::query_as("select secret, secret_hint from integration_webhook")
            .fetch_one(&w.owner)
            .await
            .unwrap();
    assert_ne!(sealed, secret);
    assert_eq!(
        open(&sealed, SECRET).unwrap(),
        secret,
        "sealed under the server's secret, readable by the sender"
    );
    assert_eq!(hint, made.body["webhook"]["secretHint"]);
    assert!(
        !w.get("/v1/integrations/webhooks", &f.admin)
            .await
            .body
            .to_string()
            .contains(&secret)
    );
    let id = made.body["webhook"]["id"].as_str().unwrap().to_owned();
    for (body, why) in [
        (
            webhook("", "https://example.com"),
            "Give the webhook a name, such as the system that receives it.",
        ),
        (
            json!({"name": "x", "url": "https://example.com"}),
            "Choose what it is told about.",
        ),
        (
            json!({"name": "x", "url": "https://example.com", "events": ["bogus"]}),
            "One of those events does not exist.",
        ),
        (
            webhook("x", "example.com"),
            "Enter a full address, such as https://example.com/hooks.",
        ),
        (
            webhook("x", "ftp://example.com"),
            "The address has to start with https://, so what is sent cannot be read on the way.",
        ),
        (
            webhook("x", "https://user:pw@example.com"),
            "Leave the user name and password out of the address.",
        ),
        (
            webhook("x", "https://example.com/a#b"),
            "Leave the # part out of the address.",
        ),
        (
            webhook("x", "https://exa<mple.com"),
            "Enter a full address, such as https://example.com/hooks.",
        ),
    ] {
        let reply = w.post("/v1/integrations/webhooks", &f.admin, &body).await;
        assert_eq!(
            (reply.status, said(&reply)),
            (StatusCode::BAD_REQUEST, why),
            "{body}"
        );
    }
    let twice = w
        .post(
            "/v1/integrations/webhooks",
            &f.admin,
            &webhook("crm", "https://example.com/other"),
        )
        .await;
    assert_eq!(
        (twice.status, said(&twice)),
        (StatusCode::CONFLICT, "Another webhook has that name.")
    );
    // Change, rotate, stop, start, delete: each on the record.
    let url = format!("/v1/integrations/webhooks/{id}");
    let changed = w
        .patch(
            &url,
            &f.admin,
            &json!({"url": "https://example.org/new", "events": ["notice.published"]}),
        )
        .await;
    assert_eq!(
        (changed.status, changed.body["webhook"]["url"].clone()),
        (StatusCode::OK, json!("https://example.org/new"))
    );
    let rotated = w
        .post(&format!("{url}/rotate-secret"), &f.admin, &json!({}))
        .await;
    let fresh = rotated.body["secret"].as_str().unwrap();
    assert_ne!(fresh, secret);
    let (current, previous): (String, Option<String>) =
        sqlx::query_as("select secret, previous_secret from integration_webhook")
            .fetch_one(&w.owner)
            .await
            .unwrap();
    assert_eq!(
        (
            open(&current, SECRET).unwrap(),
            open(&previous.unwrap(), SECRET).unwrap()
        ),
        (fresh.to_owned(), secret.clone()),
        "the old secret keeps signing for a day"
    );
    sqlx::query("update integration_webhook set consecutive_failures = 4")
        .execute(&w.owner)
        .await
        .unwrap();
    let paused = w.post(&format!("{url}/pause"), &f.admin, &json!({})).await;
    assert_eq!(
        (
            paused.body["webhook"]["status"].clone(),
            paused.body["webhook"]["pausedReason"].clone()
        ),
        (json!("paused"), json!("Paused by Person admin."))
    );
    let resumed = w.post(&format!("{url}/resume"), &f.admin, &json!({})).await;
    assert_eq!(
        (
            resumed.body["webhook"]["status"].clone(),
            resumed.body["webhook"]["consecutiveFailures"].clone(),
            resumed.body["webhook"]["pausedReason"].clone()
        ),
        (json!("active"), json!(0), json!(""))
    );
    let actions: Vec<String> =
        sqlx::query_scalar("select action from integration_audit order by created_at, id")
            .fetch_all(&w.owner)
            .await
            .unwrap();
    assert_eq!(
        actions,
        [
            "webhook.created",
            "webhook.updated",
            "webhook.secret_rotated",
            "webhook.paused",
            "webhook.resumed"
        ]
    );
    assert_eq!(
        w.get("/v1/integrations/audit", &f.admin).await.body["entries"][4]["detail"],
        "Sent to example.com: student.created, payment.recorded."
    );
    // Another institution finds nothing.
    for reply in [
        w.get(&url, &f.owner_b).await,
        w.patch(&url, &f.owner_b, &json!({"name": "Mine"})).await,
        w.post(&format!("{url}/pause"), &f.owner_b, &json!({}))
            .await,
        w.post(&format!("{url}/test"), &f.owner_b, &json!({})).await,
        w.delete(&url, &f.owner_b).await,
    ] {
        assert_eq!(reply.status, StatusCode::NOT_FOUND);
    }
    sqlx::query("insert into integration_delivery (id, workspace_id, webhook_id, event_id, type, payload) values ('d1', $1, $2, 'evt_1', 'student.created', '{}')").bind(A).bind(&id).execute(&w.owner).await.unwrap();
    assert_eq!(
        w.delete(&url, &f.admin).await.status,
        StatusCode::NO_CONTENT
    );
    assert_eq!(
        count(f, "select count(*) from integration_delivery").await,
        0,
        "its record of deliveries goes with it"
    );
    assert_eq!(w.get(&url, &f.admin).await.status, StatusCode::NOT_FOUND);
}

async fn at_most_ten_webhooks(f: &Fx) {
    let bodies: Vec<Value> = (0..13)
        .map(|n| webhook(&format!("Hook {n}"), "https://example.com/h"))
        .collect();
    let replies = support::join_all(13, |n| {
        f.world
            .post("/v1/integrations/webhooks", &f.admin, &bodies[n])
    })
    .await;
    assert_eq!(
        replies
            .iter()
            .filter(|r| r.status == StatusCode::CREATED)
            .count(),
        10
    );
    let refused = replies
        .iter()
        .find(|r| r.status == StatusCode::CONFLICT)
        .unwrap();
    assert_eq!(
        said(refused),
        "There are already 10 webhooks. Delete one that is no longer used."
    );
}

/// A request the receiver got: its headers and its body.
type Request = (Vec<(String, String)>, String);

#[derive(Clone, Default)]
struct Seen(Arc<Mutex<Vec<Request>>>);

/// A receiver on this machine that answers every request with `status`.
async fn receiver(status: u16, seen: Seen) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    tokio::spawn(async move {
        loop {
            let Ok((mut socket, _)) = listener.accept().await else {
                return;
            };
            let seen = seen.clone();
            tokio::spawn(async move {
                let mut buffer = Vec::new();
                let mut chunk = [0_u8; 4096];
                let (head, body) = loop {
                    let n = socket.read(&mut chunk).await.unwrap_or(0);
                    if n == 0 {
                        return;
                    }
                    buffer.extend_from_slice(&chunk[..n]);
                    let text = String::from_utf8_lossy(&buffer).into_owned();
                    if let Some((head, rest)) = text.split_once("\r\n\r\n") {
                        let length = head
                            .lines()
                            .find_map(|l| {
                                l.to_ascii_lowercase()
                                    .strip_prefix("content-length:")
                                    .and_then(|v| v.trim().parse::<usize>().ok())
                            })
                            .unwrap_or(0);
                        if rest.len() >= length {
                            break (head.to_owned(), rest.to_owned());
                        }
                    }
                };
                let headers = head
                    .lines()
                    .skip(1)
                    .filter_map(|l| {
                        l.split_once(':')
                            .map(|(k, v)| (k.trim().to_ascii_lowercase(), v.trim().to_owned()))
                    })
                    .collect();
                seen.0.lock().unwrap().push((headers, body));
                let _ = socket
                    .write_all(
                        format!(
                            "HTTP/1.1 {status} X\r\ncontent-length: 0\r\nconnection: close\r\n\r\n"
                        )
                        .as_bytes(),
                    )
                    .await;
            });
        }
    });
    format!("http://{address}/hook")
}

async fn a_test_event(f: &Fx) {
    let w = &f.world;
    let seen = Seen::default();
    let url = receiver(200, seen.clone()).await;
    let made = w
        .post(
            "/v1/integrations/webhooks",
            &f.admin,
            &webhook("Local", &url),
        )
        .await;
    assert_eq!(made.status, StatusCode::CREATED, "{}", made.body);
    let (id, secret) = (
        made.body["webhook"]["id"].as_str().unwrap().to_owned(),
        made.body["secret"].as_str().unwrap().to_owned(),
    );
    let sent = w
        .post(
            &format!("/v1/integrations/webhooks/{id}/test"),
            &f.admin,
            &json!({}),
        )
        .await;
    assert_eq!(sent.status, StatusCode::OK, "{}", sent.body);
    let delivery = &sent.body["delivery"];
    assert_eq!(
        (
            delivery["status"].clone(),
            delivery["attempts"].clone(),
            delivery["responseStatus"].clone(),
            delivery["type"].clone()
        ),
        (
            json!("delivered"),
            json!(1),
            json!(200),
            json!("webhook.test")
        )
    );
    assert_eq!(delivery["log"][0]["status"], 200);
    let got = seen.0.lock().unwrap().clone();
    assert_eq!(got.len(), 1);
    let header = |name: &str| {
        got[0]
            .0
            .iter()
            .find(|(k, _)| k == name)
            .map(|(_, v)| v.clone())
            .unwrap()
    };
    assert_eq!(header("webhook-id"), delivery["eventId"].as_str().unwrap());
    assert_eq!(header("user-agent"), "Slatepencil-Webhooks/1");
    let timestamp: i64 = header("webhook-timestamp").parse().unwrap();
    assert!(
        verifies(
            &secret,
            &header("webhook-signature"),
            &header("webhook-id"),
            timestamp,
            &got[0].1
        ),
        "the receiver can verify what it was sent"
    );
    assert_eq!(
        serde_json::from_str::<Value>(&got[0].1).unwrap()["data"]["webhookId"],
        id
    );
    assert_eq!(count(f, "select count(*) from integration_audit where action = 'webhook.tested' and detail = 'The receiver accepted it.'").await, 1);
    // A receiver that fails: said plainly, tried once, and no mark against the webhook's health.
    let failing = receiver(500, Seen::default()).await;
    w.patch(
        &format!("/v1/integrations/webhooks/{id}"),
        &f.admin,
        &json!({"url": failing}),
    )
    .await;
    let bad = w
        .post(
            &format!("/v1/integrations/webhooks/{id}/test"),
            &f.admin,
            &json!({}),
        )
        .await;
    assert_eq!(
        (
            bad.body["delivery"]["status"].clone(),
            bad.body["delivery"]["error"].clone(),
            bad.body["delivery"]["attempts"].clone()
        ),
        (
            json!("failed"),
            json!("The receiver answered 500."),
            json!(1)
        )
    );
    assert_eq!(
        count(f, "select consecutive_failures from integration_webhook").await,
        0
    );
    // Nobody listening.
    w.patch(
        &format!("/v1/integrations/webhooks/{id}"),
        &f.admin,
        &json!({"url": "http://127.0.0.1:1/hook"}),
    )
    .await;
    let refused = w
        .post(
            &format!("/v1/integrations/webhooks/{id}/test"),
            &f.admin,
            &json!({}),
        )
        .await;
    assert_eq!(
        refused.body["delivery"]["error"],
        "The receiver refused the connection."
    );
    // It works on a stopped webhook, and its test does not count in the week's numbers.
    w.post(
        &format!("/v1/integrations/webhooks/{id}/pause"),
        &f.admin,
        &json!({}),
    )
    .await;
    assert_eq!(
        w.post(
            &format!("/v1/integrations/webhooks/{id}/test"),
            &f.admin,
            &json!({})
        )
        .await
        .status,
        StatusCode::OK
    );
    let listed = w.get("/v1/integrations/webhooks", &f.admin).await;
    assert_eq!(
        (
            listed.body["webhooks"][0]["delivered7d"].clone(),
            listed.body["webhooks"][0]["failed7d"].clone(),
            listed.body["webhooks"][0]["successRate"].clone()
        ),
        (json!(0), json!(0), Value::Null)
    );
    assert_eq!(
        count(
            f,
            "select count(*) from integration_delivery where next_attempt_at is not null"
        )
        .await,
        0,
        "nothing is left for the background sender to repeat"
    );
}

fn d(n: u32) -> String {
    format!("00000000-0000-4000-a000-{n:012}")
}

async fn deliveries_and_overview(f: &Fx) {
    let w = &f.world;
    let made = w
        .post(
            "/v1/integrations/webhooks",
            &f.admin,
            &webhook("CRM", "https://example.com/h"),
        )
        .await;
    let id = made.body["webhook"]["id"].as_str().unwrap().to_owned();
    for (n, status) in [
        (1, "delivered"),
        (2, "delivered"),
        (3, "failed"),
        (4, "pending"),
    ] {
        sqlx::query(
            "insert into integration_delivery (id, workspace_id, webhook_id, event_id, type, payload, status, attempts, next_attempt_at, created_at)
             values ($1, $2, $3, $4, 'student.created', '{\"type\":\"student.created\"}', $5, 1, $6::timestamp, (now() at time zone 'utc') - make_interval(mins => $7))",
        )
        .bind(format!("00000000-0000-4000-a000-{n:012}"))
        .bind(A)
        .bind(&id)
        .bind(format!("evt_{n}"))
        .bind(status)
        .bind((status == "pending").then_some("2999-01-01 00:00:00"))
        .bind(n)
        .execute(&w.owner)
        .await
        .unwrap();
    }
    let all = w
        .get(
            &format!("/v1/integrations/webhooks/{id}/deliveries"),
            &f.admin,
        )
        .await;
    assert_eq!(all.body["total"], 4);
    let ids: Vec<&str> = all.body["deliveries"]
        .as_array()
        .unwrap()
        .iter()
        .map(|d| d["id"].as_str().unwrap())
        .collect();
    assert_eq!(ids, [d(1), d(2), d(3), d(4)], "newest first");
    assert_eq!(
        all.body["deliveries"][3]["nextAttemptAt"],
        "2999-01-01T00:00:00.000Z"
    );
    assert_eq!(all.body["deliveries"][0]["nextAttemptAt"], Value::Null);
    let failed = w
        .get(
            &format!("/v1/integrations/webhooks/{id}/deliveries?status=failed"),
            &f.admin,
        )
        .await;
    assert_eq!(
        (
            failed.body["total"].clone(),
            failed.body["deliveries"].as_array().unwrap().len()
        ),
        (json!(1), 1)
    );
    let page = w
        .get(
            &format!("/v1/integrations/webhooks/{id}/deliveries?limit=1&offset=1"),
            &f.admin,
        )
        .await;
    assert_eq!(
        (
            page.body["deliveries"][0]["id"].clone(),
            page.body["total"].clone()
        ),
        (json!(d(2)), json!(4))
    );
    let bad = w
        .get(
            &format!("/v1/integrations/webhooks/{id}/deliveries?status=lost"),
            &f.admin,
        )
        .await;
    assert_eq!(
        (bad.status, said(&bad)),
        (
            StatusCode::BAD_REQUEST,
            "Choose pending, delivered or failed."
        )
    );
    assert_eq!(
        w.get(
            &format!("/v1/integrations/webhooks/{id}/deliveries"),
            &f.owner_b
        )
        .await
        .status,
        StatusCode::NOT_FOUND
    );
    // Sending a finished one again carries the same event id.
    let again = w
        .post(
            &format!("/v1/integrations/webhooks/{id}/deliveries/{}/resend", d(3)),
            &f.admin,
            &json!({}),
        )
        .await;
    assert_eq!(again.status, StatusCode::OK, "{}", again.body);
    assert_eq!(
        (
            again.body["delivery"]["eventId"].clone(),
            again.body["delivery"]["status"].clone()
        ),
        (json!("evt_3"), json!("pending"))
    );
    assert_eq!(
        count(
            f,
            &format!(
                "select count(*) from integration_delivery where resend_of = '{}'",
                d(3)
            )
        )
        .await,
        1
    );
    let pending = w
        .post(
            &format!("/v1/integrations/webhooks/{id}/deliveries/{}/resend", d(4)),
            &f.admin,
            &json!({}),
        )
        .await;
    assert_eq!(
        (pending.status, said(&pending)),
        (StatusCode::CONFLICT, "That one is still being tried.")
    );
    let missing = w.post(&format!("/v1/integrations/webhooks/{id}/deliveries/3f2c1a9e-0000-4000-8000-000000000001/resend"), &f.admin, &json!({})).await;
    assert_eq!(
        (missing.status, said(&missing)),
        (StatusCode::NOT_FOUND, "That delivery was not found.")
    );
    w.post(
        &format!("/v1/integrations/webhooks/{id}/pause"),
        &f.admin,
        &json!({}),
    )
    .await;
    let stopped = w
        .post(
            &format!("/v1/integrations/webhooks/{id}/deliveries/{}/resend", d(1)),
            &f.admin,
            &json!({}),
        )
        .await;
    assert_eq!(
        (stopped.status, said(&stopped)),
        (
            StatusCode::CONFLICT,
            "Start the webhook again before sending anything to it."
        )
    );
    make_key(f, &["org.read"]).await;
    let overview = w.get("/v1/integrations/overview", &f.admin).await;
    let o = &overview.body;
    assert_eq!(
        (
            o["clients"].clone(),
            o["activeClients"].clone(),
            o["endpoints"].clone(),
            o["needAttention"].clone()
        ),
        (json!(1), json!(1), json!(1), json!(0))
    );
    assert_eq!(
        (
            o["delivered7d"].clone(),
            o["failed7d"].clone(),
            o["successRate"].clone()
        ),
        (json!(2), json!(1), json!(67))
    );
    assert_eq!(o["allowInsecure"], true);
    assert!(
        o["apiBase"]
            .as_str()
            .unwrap()
            .ends_with("/api/ims/oneroster/rostering/v1p2")
    );
}

async fn a_failure_leaves_nothing(f: &Fx) {
    sqlx::raw_sql(
        "create function refuse_audit() returns trigger language plpgsql as $$ begin raise exception 'no audit today'; end $$;
         create trigger refuse_audit before insert on integration_audit for each row execute function refuse_audit();",
    )
    .execute(&f.world.owner)
    .await
    .unwrap();
    let key = f
        .world
        .post(
            "/v1/integrations/clients",
            &f.admin,
            &json!({"name": "Sync", "scopes": ["org.read"]}),
        )
        .await;
    let hook = f
        .world
        .post(
            "/v1/integrations/webhooks",
            &f.admin,
            &webhook("CRM", "https://example.com/h"),
        )
        .await;
    for reply in [&key, &hook] {
        assert_eq!(reply.status, StatusCode::INTERNAL_SERVER_ERROR);
        assert!(!reply.body.to_string().contains("no audit today"));
    }
    assert_eq!(
        count(f, "select count(*) from integration_client").await,
        0,
        "no key without its record"
    );
    assert_eq!(
        count(f, "select count(*) from integration_webhook").await,
        0
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn integrations_end_to_end() {
    let _ = tracing_subscriber::fmt().with_test_writer().try_init();
    let server = TempPostgres::start()
        .await
        .expect("start the throwaway PostgreSQL");
    macro_rules! case {
        ($name:ident) => {{
            let f = fixture(&server).await;
            $name(&f).await;
        }};
    }
    case!(who_may_manage);
    case!(keys);
    case!(replacing_and_ending_a_key);
    case!(at_most_twenty_keys);
    case!(the_roster);
    case!(webhooks);
    case!(at_most_ten_webhooks);
    case!(a_test_event);
    case!(deliveries_and_overview);
    case!(a_failure_leaves_nothing);
}
