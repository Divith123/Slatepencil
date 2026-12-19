//! The small routes of the platform end to end: which sign-in methods are offered, the development
//! inbox, the log of access changes and the upload of an image. The real router and SQL on a private
//! PostgreSQL, as the unprivileged role. Each case repeats something the legacy `auth`, `email`,
//! `security` and `storage` modules promise (`security-log.e2e-spec.ts` for the log).

#![allow(
    clippy::panic,
    clippy::case_sensitive_file_extension_comparisons,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::assert_is_empty,
    clippy::similar_names,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::too_many_lines
)]

#[path = "../kits/io/mod.rs"]
mod io_kit;
#[path = "../support/mod.rs"]
mod support;

use std::sync::{Arc, Mutex};

use api::{
    email::{InboxMessage, dev_mail_from, remember_mail},
    security::{Event, record},
    storage::{Boxed, ObjectStore, StoreError, Stored},
};
use http::StatusCode;
use io_kit::Rig;
use persistence::{tenant::TenantTx, testing::TempPostgres};
use serde_json::{Value, json};

const A: &str = "w-io-alpha";
const B: &str = "w-io-bravo";
const C: &str = "w-io-charlie";

struct Fx {
    rig: Rig,
    owner: String,
    owner_id: String,
    admin: String,
    owner_b: String,
    owner_c: String,
    refused: Vec<(&'static str, String)>,
}

async fn fixture(server: &TempPostgres) -> Fx {
    let rig = Rig::new(server).await;
    let w = &rig.world;
    let (founder, owner) = w.person("owner-a").await;
    w.workspace(A, &founder).await;
    w.member(A, &founder, "owner").await;
    let (founder_b, owner_b) = w.person("owner-b").await;
    w.workspace(B, &founder_b).await;
    w.member(B, &founder_b, "owner").await;
    let (founder_c, owner_c) = w.person("owner-c").await;
    w.workspace(C, &founder_c).await;
    w.member(C, &founder_c, "owner").await;
    sqlx::query("update workspace set timezone = 'Asia/Kolkata' where id = $1")
        .bind(A)
        .execute(&w.owner)
        .await
        .unwrap();
    sqlx::query("update workspace set timezone = 'Not/AZone' where id = $1")
        .bind(C)
        .execute(&w.owner)
        .await
        .unwrap();
    let (_, admin) = w.staff_member(A, "admin", "admin").await;
    let mut refused = Vec::new();
    for role in [
        "teacher",
        "accountant",
        "front-desk",
        "staff",
        "gate",
        "canteen",
        "guardian",
    ] {
        let (_, cookie) = w.staff_member(A, role, role).await;
        refused.push((role, cookie));
    }
    Fx {
        rig,
        owner,
        owner_id: founder,
        admin,
        owner_b,
        owner_c,
        refused,
    }
}

// --- sign-in methods ---------------------------------------------------------------------------

async fn the_sign_in_methods_are_public(f: &Fx) {
    let reply = f.rig.call_as(None, "GET", "/v1/meta/auth", None).await;
    assert_eq!(reply.status, StatusCode::OK);
    let body = reply.json();
    for always in ["emailPassword", "emailOtp", "passkey", "twoFactor", "sso"] {
        assert_eq!(body[always], true, "{always}");
    }
    // No client id is set in the test environment, so no social button is offered.
    assert_eq!(
        body["social"],
        json!({"google": false, "apple": false, "microsoft": false})
    );
    let keys: Vec<&String> = body.as_object().unwrap().keys().collect();
    assert_eq!(keys.len(), 6, "nothing else is said: {keys:?}");
}

fn env<'a>(pairs: &'a [(&'a str, &'a str)]) -> impl Fn(&str) -> Option<String> + 'a {
    move |name| {
        pairs
            .iter()
            .find(|(k, _)| *k == name)
            .map(|(_, v)| (*v).to_owned())
    }
}

fn the_social_buttons_follow_the_configuration() {
    let social = |pairs: &[(&str, &str)]| {
        let meta = api::auth::meta_from(env(pairs));
        (meta.social.google, meta.social.apple, meta.social.microsoft)
    };
    assert_eq!(social(&[]), (false, false, false));
    assert_eq!(
        social(&[
            ("GOOGLE_CLIENT_ID", "id"),
            ("GOOGLE_CLIENT_SECRET", "secret")
        ]),
        (true, false, false)
    );
    assert_eq!(
        social(&[
            ("APPLE_CLIENT_ID", "a"),
            ("APPLE_CLIENT_SECRET", "b"),
            ("MICROSOFT_CLIENT_ID", "c"),
            ("MICROSOFT_CLIENT_SECRET", "d")
        ]),
        (false, true, true)
    );
    // Both halves are needed, and blank is not set.
    assert_eq!(social(&[("GOOGLE_CLIENT_ID", "id")]), (false, false, false));
    assert_eq!(
        social(&[("GOOGLE_CLIENT_SECRET", "secret")]),
        (false, false, false)
    );
    assert_eq!(
        social(&[("GOOGLE_CLIENT_ID", "id"), ("GOOGLE_CLIENT_SECRET", "   ")]),
        (false, false, false)
    );
    assert_eq!(
        social(&[
            ("GOOGLE_CLIENT_ID", " id "),
            ("GOOGLE_CLIENT_SECRET", " s ")
        ]),
        (true, false, false)
    );
}

// --- the development inbox ---------------------------------------------------------------------

fn mail(to: &str, subject: &str) -> InboxMessage {
    InboxMessage {
        to: to.to_owned(),
        subject: subject.to_owned(),
        text: format!("Your code is 123456 ({subject})"),
        at: "2026-01-01T00:00:00.000Z".to_owned(),
    }
}

async fn the_dev_inbox_answers_only_in_console_development(f: &Fx) {
    let k = &f.rig;
    let ask = |query: &str| {
        let path = format!("/v1/meta/dev-mail{query}");
        async move { k.call_as(None, "GET", &path, None).await }
    };
    // Public: no cookie. With no address, or a blank one, there is nothing to look up.
    for query in ["", "?email=", "?other=x"] {
        let reply = ask(query).await;
        assert_eq!(
            (reply.status, reply.detail()),
            (StatusCode::NOT_FOUND, "Not found.".into()),
            "{query}"
        );
    }
    let long = ask(&format!("?email={}", "x".repeat(255))).await;
    assert_eq!(
        (long.status, long.detail()),
        (
            StatusCode::BAD_REQUEST,
            "email must be shorter than or equal to 254 characters".into()
        )
    );
    assert_eq!(
        ask(&format!("?email={}", "x".repeat(254))).await.status,
        StatusCode::OK
    );
    // Nothing yet, then the latest message to the address, whatever the case, trimmed.
    let none = ask("?email=nobody-inbox@example.test").await;
    assert_eq!(
        (none.status, none.json()),
        (StatusCode::OK, json!({"message": null}))
    );
    remember_mail(mail("Asha-Inbox@Example.Test", "first"));
    remember_mail(mail("someone-else@example.test", "other"));
    remember_mail(mail("asha-inbox@example.test", "second"));
    let found = ask("?email=asha-inbox@example.test").await.json();
    assert_eq!(found["message"]["subject"], "second");
    assert_eq!(found["message"]["to"], "asha-inbox@example.test");
    assert_eq!(found["message"].as_object().unwrap().len(), 4);
    let padded = ask("?email=%20ASHA-INBOX@example.test%20").await.json();
    assert_eq!(padded["message"]["subject"], "second");
    // Old messages fall off past fifty.
    remember_mail(mail("oldest-inbox@example.test", "oldest"));
    for n in 0..50 {
        remember_mail(mail(&format!("filler-{n}@example.test"), "filler"));
    }
    let oldest = ask("?email=oldest-inbox@example.test").await.json();
    assert_eq!(oldest, json!({"message": null}));
}

fn the_dev_inbox_is_off_in_production_and_with_a_real_mail_driver() {
    let asks = |pairs: &[(&str, &str)], email: Option<&str>| {
        dev_mail_from(email, &env(pairs)).map(|m| m.is_some())
    };
    // Console development (the default) answers; the message is none here.
    assert!(!asks(&[], Some("a@b.test")).unwrap());
    let development = [("NODE_ENV", "development"), ("EMAIL_DRIVER", "console")];
    assert!(!asks(&development, Some("a@b.test")).unwrap());
    assert!(!asks(&[("NODE_ENV", "test")], Some("a@b.test")).unwrap());
    // Never in production, and never beside a real driver.
    for pairs in [
        vec![("NODE_ENV", "production")],
        vec![("NODE_ENV", "production"), ("EMAIL_DRIVER", "console")],
        vec![("EMAIL_DRIVER", "smtp")],
        vec![("EMAIL_DRIVER", "resend")],
        vec![("NODE_ENV", " production ")],
    ] {
        let refused = asks(&pairs, Some("a@b.test")).unwrap_err();
        assert_eq!(refused.status(), 404, "{pairs:?}");
    }
    // Blank settings are unset ones.
    assert!(
        asks(
            &[("NODE_ENV", "  "), ("EMAIL_DRIVER", "")],
            Some("a@b.test")
        )
        .is_ok()
    );
    // No address is a 404 whatever the settings.
    assert_eq!(asks(&[], None).unwrap_err().status(), 404);
    assert_eq!(asks(&[], Some("")).unwrap_err().status(), 404);
}

// --- the log of access changes -----------------------------------------------------------------

async fn who_reads_the_log(f: &Fx) {
    let k = &f.rig;
    let signed_out = k.call_as(None, "GET", "/v1/security/events", None).await;
    assert_eq!(signed_out.status, StatusCode::UNAUTHORIZED);
    for (role, cookie) in &f.refused {
        let reply = k.get("/v1/security/events", cookie).await;
        assert_eq!(
            (reply.status, reply.code()),
            (StatusCode::FORBIDDEN, "forbidden".into()),
            "{role}"
        );
    }
    for cookie in [&f.owner, &f.admin] {
        let reply = k.get("/v1/security/events", cookie).await;
        assert_eq!(
            (reply.status, reply.json()),
            (StatusCode::OK, json!({"events": []}))
        );
    }
    let stale = k.in_tab("GET", "/v1/security/events", &f.admin, B).await;
    assert_eq!(
        (stale.status, stale.code()),
        (StatusCode::CONFLICT, "workspace-changed".into())
    );
}

async fn the_newest_entries_first_in_the_institutions_own_zone(f: &Fx) {
    let k = &f.rig;
    // 23:30 UTC on 1 March is 05:00 on 2 March in Kolkata; an unknown zone reads as UTC.
    sqlx::query(
        "insert into security_event (id, workspace_id, kind, summary, actor_name, created_at) values
           ('b', $1, 'member.joined', 'second', 'Someone', timestamp '2026-03-01 23:30:00'),
           ('a', $1, 'member.removed', 'first', 'Someone', timestamp '2026-03-01 23:30:00'),
           ('c', $1, 'invitation.sent', 'older', 'Other', timestamp '2026-02-28 18:29:59'),
           ('d', $2, 'member.joined', 'unknown zone', 'Someone', timestamp '2026-03-01 23:30:00'),
           ('e', $3, 'member.joined', 'theirs', 'Someone', timestamp '2026-03-01 23:30:00')",
    )
    .bind(A)
    .bind(C)
    .bind(B)
    .execute(&k.world.owner)
    .await
    .unwrap();
    let log = k.get("/v1/security/events", &f.owner).await.json();
    assert_eq!(
        log["events"],
        json!([
            {"id": "b", "kind": "member.joined", "summary": "second", "byName": "Someone", "on": "2026-03-02", "time": "05:00"},
            {"id": "a", "kind": "member.removed", "summary": "first", "byName": "Someone", "on": "2026-03-02", "time": "05:00"},
            {"id": "c", "kind": "invitation.sent", "summary": "older", "byName": "Other", "on": "2026-02-28", "time": "23:59"},
        ]),
        "newest first, the later id first on a tie, in the institution's own zone"
    );
    let unknown = k.get("/v1/security/events", &f.owner_c).await.json();
    assert_eq!(
        (
            unknown["events"][0]["on"].as_str(),
            unknown["events"][0]["time"].as_str()
        ),
        (Some("2026-03-01"), Some("23:30"))
    );
    let theirs = k.get("/v1/security/events", &f.owner_b).await.json();
    assert_eq!(theirs["events"].as_array().unwrap().len(), 1);
    assert_eq!(
        theirs["events"][0]["summary"], "theirs",
        "an institution reads only its own"
    );
}

async fn no_more_than_a_page(f: &Fx) {
    let k = &f.rig;
    sqlx::query(
        "insert into security_event (id, workspace_id, kind, summary, actor_name, created_at)
         select 'e' || n, $1, 'member.joined', 'entry ' || n, 'Synthetic', timestamp '2026-01-01' + n * interval '1 second'
           from generate_series(0, 54) n",
    )
    .bind(A)
    .execute(&k.world.owner)
    .await
    .unwrap();
    let log = k.get("/v1/security/events", &f.owner).await.json();
    let list = log["events"].as_array().unwrap();
    assert_eq!(list.len(), 50);
    assert_eq!(list[0]["summary"], "entry 54");
    assert_eq!(list[49]["summary"], "entry 5");
}

async fn an_entry_stands_or_falls_with_the_change(f: &Fx) {
    let k = &f.rig;
    let event = |summary: &str| Event {
        kind: "member.role-changed",
        summary: summary.to_owned(),
        details: json!({"from": "teacher", "to": "accountant"}),
        actor_id: Some(&f.owner_id),
        actor_name: "Person owner-a",
    };
    // A change that is rolled back leaves no entry.
    let mut tx = TenantTx::begin(&k.world.app_pool, A).await.unwrap();
    record(
        tx.conn(),
        A,
        &event("changed Asha's role from Teacher to Accountant"),
    )
    .await
    .unwrap();
    drop(tx);
    assert_eq!(
        k.get("/v1/security/events", &f.owner).await.json()["events"],
        json!([])
    );
    // One that is committed shows, with who did it and when (now, in UTC).
    let mut tx = TenantTx::begin(&k.world.app_pool, A).await.unwrap();
    record(
        tx.conn(),
        A,
        &event("changed Asha's role from Teacher to Accountant"),
    )
    .await
    .unwrap();
    tx.commit().await.unwrap();
    let log = k.get("/v1/security/events", &f.owner).await.json();
    assert_eq!(
        log["events"][0]["summary"],
        "changed Asha's role from Teacher to Accountant"
    );
    assert_eq!(log["events"][0]["byName"], "Person owner-a");
    let (details, actor, age): (Value, Option<String>, f64) = sqlx::query_as(
        "select details, actor_id, extract(epoch from (now() at time zone 'utc') - created_at)::float8 from security_event",
    )
    .fetch_one(&k.world.owner)
    .await
    .unwrap();
    assert_eq!(
        (details, actor),
        (
            json!({"from": "teacher", "to": "accountant"}),
            Some(f.owner_id.clone())
        )
    );
    assert!(
        (0.0..60.0).contains(&age),
        "stamped at the moment of the change, in UTC: {age}"
    );
    // Another institution's row-level security hides it even for a query that forgets the filter.
    let mut other = TenantTx::begin(&k.world.app_pool, B).await.unwrap();
    let visible: i64 = sqlx::query_scalar("select count(*) from security_event")
        .fetch_one(other.conn())
        .await
        .unwrap();
    assert_eq!(visible, 0);
}

async fn the_log_isolates_on_its_own(f: &Fx) {
    let k = &f.rig;
    sqlx::query("insert into security_event (id, workspace_id, kind, summary, actor_name) values ('mine', $1, 'member.joined', 'joined A', 'x'), ('theirs', $2, 'member.joined', 'joined B', 'x')")
        .bind(A)
        .bind(B)
        .execute(&k.world.owner)
        .await
        .unwrap();
    let router = k.without_rls();
    let reply = k
        .raw(
            &router,
            "GET",
            "/v1/security/events",
            Some(&f.owner_b),
            &[],
            Vec::new(),
        )
        .await;
    let text = reply.text();
    assert!(
        text.contains("joined B") && !text.contains("joined A"),
        "{text}"
    );
}

// --- the upload of an image --------------------------------------------------------------------

/// Standard base64 with padding.
fn b64(bytes: impl AsRef<[u8]>) -> String {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::new();
    for chunk in bytes.as_ref().chunks(3) {
        let n = chunk
            .iter()
            .enumerate()
            .fold(0u32, |n, (i, b)| n | (u32::from(*b) << (16 - 8 * i)));
        for i in 0..4 {
            if i <= chunk.len() {
                out.push(char::from(ALPHABET[((n >> (18 - 6 * i)) & 63) as usize]));
            } else {
                out.push('=');
            }
        }
    }
    out
}

/// A store that remembers how it was asked to keep each object.
#[derive(Default)]
struct Recording {
    kept: Mutex<Vec<(String, String, bool)>>,
}

impl ObjectStore for Recording {
    fn configured(&self) -> bool {
        true
    }

    fn public_url(&self, key: &str) -> String {
        format!("https://files.example.test/bucket/{key}")
    }

    fn put<'a>(
        &'a self,
        key: &'a str,
        _: Vec<u8>,
        content_type: &'a str,
        attachment: bool,
    ) -> Boxed<'a, Result<(), StoreError>> {
        self.kept
            .lock()
            .unwrap()
            .push((key.to_owned(), content_type.to_owned(), attachment));
        Box::pin(std::future::ready(Ok(())))
    }

    fn get<'a>(&'a self, _: &'a str) -> Boxed<'a, Result<Option<Stored>, StoreError>> {
        Box::pin(std::future::ready(Ok(None)))
    }

    fn delete<'a>(&'a self, _: &'a [String]) -> Boxed<'a, ()> {
        Box::pin(std::future::ready(()))
    }
}

fn png(extra: usize) -> String {
    let mut bytes = vec![0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a];
    bytes.extend(std::iter::repeat_n(7u8, extra));
    format!("data:image/png;base64,{}", b64(bytes))
}

fn upload_body(data_url: &str, folder: Option<&str>) -> Value {
    match folder {
        Some(folder) => json!({"dataUrl": data_url, "folder": folder}),
        None => json!({"dataUrl": data_url}),
    }
}

async fn who_may_upload(f: &Fx) {
    let k = &f.rig;
    let body = upload_body(&png(10), None);
    assert_eq!(
        k.call_as(None, "POST", "/v1/storage/upload", Some(&body))
            .await
            .status,
        StatusCode::UNAUTHORIZED
    );
    let parent = k.post("/v1/storage/upload", &f.refused[6].1, &body).await;
    assert_eq!(
        (parent.status, parent.code()),
        (StatusCode::FORBIDDEN, "forbidden".into())
    );
    assert_eq!(f.refused[6].0, "guardian");
    let stale = k
        .raw(
            &k.bare(),
            "POST",
            "/v1/storage/upload",
            Some(&f.admin),
            &[("x-workspace-id", B), ("content-type", "application/json")],
            serde_json::to_vec(&body).unwrap(),
        )
        .await;
    assert_eq!(
        (stale.status, stale.code()),
        (StatusCode::CONFLICT, "workspace-changed".into())
    );
    assert!(
        k.store.keys().is_empty(),
        "nothing was kept for those who may not"
    );
    // Any member of staff may, and so may someone who has no institution yet.
    let (_, loner) = k.world.person("loner").await;
    for cookie in [&f.admin, &f.refused[0].1, &loner] {
        assert_eq!(
            k.post("/v1/storage/upload", cookie, &body).await.status,
            StatusCode::CREATED
        );
    }
}

async fn an_image_is_kept_under_the_persons_own_folder(f: &Fx) {
    let k = &f.rig;
    let user = f.owner_id.clone();
    let made = k
        .post(
            "/v1/storage/upload",
            &f.owner,
            &upload_body(&png(100), Some("logos")),
        )
        .await;
    assert_eq!(made.status, StatusCode::CREATED, "{}", made.text());
    let url = made.json()["url"].as_str().unwrap().to_owned();
    let keys = k.store.keys();
    assert_eq!(keys.len(), 1);
    assert!(
        keys[0].starts_with(&format!("users/{user}/logos/")) && keys[0].ends_with(".png"),
        "{keys:?}"
    );
    assert_eq!(
        url,
        format!("memory://assets/{}", keys[0]),
        "the address is the store's"
    );
    let (bytes, content_type) = k.store.read(&keys[0]).unwrap();
    assert_eq!((bytes.len(), content_type.as_str()), (108, "image/png"));
    // The folder is reduced to safe characters, and "assets" when nothing is left.
    for (sent, folder) in [
        (Some("../etc/passwd"), "etcpasswd"),
        (Some("a b/c"), "abc"),
        (Some("logos_2025-a"), "logos_2025-a"),
        (Some("../.."), "assets"),
        (Some(""), "assets"),
        (None, "assets"),
        (Some("é"), "assets"),
    ] {
        let reply = k
            .post("/v1/storage/upload", &f.owner, &upload_body(&png(1), sent))
            .await;
        assert_eq!(reply.status, StatusCode::CREATED, "{sent:?}");
        assert!(
            reply.json()["url"]
                .as_str()
                .unwrap()
                .contains(&format!("users/{user}/{folder}/")),
            "{sent:?}: {}",
            reply.text()
        );
    }
    // Never outside the person's own folder, whatever is sent.
    assert!(
        k.store
            .keys()
            .iter()
            .all(|key| key.starts_with(&format!("users/{user}/")))
    );
    assert_eq!(
        k.post(
            "/v1/storage/upload",
            &f.owner,
            &upload_body(&png(1), Some(&"x".repeat(61)))
        )
        .await
        .detail(),
        "folder must be shorter than or equal to 60 characters"
    );
}

async fn a_picture_is_what_it_says_it_is(f: &Fx) {
    let k = &f.rig;
    let svg = |text: &str| format!("data:image/svg+xml;base64,{}", b64(text));
    for (data_url, said) in [
        ("hello".to_owned(), "That is not a picture."),
        ("data:image/png,abc".to_owned(), "That is not a picture."),
        (
            "data:text/html;base64,PGI+".to_owned(),
            "Use a PNG, JPEG, WebP, GIF or SVG image.",
        ),
        (
            "data:image/bmp;base64,AAAA".to_owned(),
            "Use a PNG, JPEG, WebP, GIF or SVG image.",
        ),
        (
            format!("data:image/png;base64,{}", b64(b"MZ\x90\0")),
            "That file is not what its name says it is.",
        ),
        ("data:image/png;base64,".to_owned(), "That file is empty."),
        (
            "data:image/svg+xml,%E0%A4%A".to_owned(),
            "That SVG could not be read.",
        ),
        (svg(""), "That picture is empty."),
        (
            svg("<html></html>"),
            "That SVG cannot be used as a logo. Export it as a PNG instead.",
        ),
        (
            svg("<svg><script>alert(1)</script></svg>"),
            "That SVG cannot be used as a logo. Export it as a PNG instead.",
        ),
        (
            svg("<svg onload=\"x()\"></svg>"),
            "That SVG cannot be used as a logo. Export it as a PNG instead.",
        ),
        (
            svg("<svg><a href='javascript:alert(1)'/></svg>"),
            "That SVG cannot be used as a logo. Export it as a PNG instead.",
        ),
    ] {
        let reply = k
            .post(
                "/v1/storage/upload",
                &f.owner,
                &upload_body(&data_url, None),
            )
            .await;
        assert_eq!(
            (reply.status, reply.detail()),
            (StatusCode::BAD_REQUEST, said.into()),
            "{}",
            &data_url[..data_url.len().min(60)]
        );
    }
    // A picture over 100 KB, through the module's own router: the application's layers cap a body at 64 KiB.
    let router = k.only(api::storage::routes());
    let body = serde_json::to_vec(&upload_body(
        &svg(&format!("<svg>{}</svg>", "x".repeat(100 * 1024))),
        None,
    ))
    .unwrap();
    let big = k
        .raw(
            &router,
            "POST",
            "/v1/storage/upload",
            Some(&f.owner),
            &[("content-type", "application/json")],
            body,
        )
        .await;
    assert_eq!(
        (big.status, big.detail()),
        (
            StatusCode::BAD_REQUEST,
            "SVG files must be under 100KB. Export a PNG for larger artwork.".into()
        )
    );
    assert!(k.store.keys().is_empty(), "a refused picture is never kept");
    // A plain SVG is kept as sent, and an HTML page dressed as one is not.
    let ok = k
        .post(
            "/v1/storage/upload",
            &f.owner,
            &upload_body(
                &svg("<svg xmlns='http://www.w3.org/2000/svg'><rect/></svg>"),
                None,
            ),
        )
        .await;
    assert_eq!(ok.status, StatusCode::CREATED);
    let key = &k.store.keys()[0];
    assert!(key.ends_with(".svg"));
    assert_eq!(k.store.read(key).unwrap().1, "image/svg+xml");
}

async fn an_svg_is_served_as_a_download(f: &mut Fx) {
    let recording = Arc::new(Recording::default());
    let router = {
        let store: Arc<dyn ObjectStore> = recording.clone();
        f.rig
            .world
            .router
            .clone()
            .layer(axum::Extension(api::storage::Objects::new(store)))
    };
    let svg = format!(
        "data:image/svg+xml;base64,{}",
        b64("<svg xmlns='http://www.w3.org/2000/svg'><rect/></svg>")
    );
    for (data_url, svg_expected) in [(svg, true), (png(1), false)] {
        let body = serde_json::to_vec(&upload_body(&data_url, None)).unwrap();
        let reply = f
            .rig
            .raw(
                &router,
                "POST",
                "/v1/storage/upload",
                Some(&f.owner),
                &[("content-type", "application/json")],
                body,
            )
            .await;
        assert_eq!(reply.status, StatusCode::CREATED, "{}", reply.text());
        assert!(
            reply.json()["url"]
                .as_str()
                .unwrap()
                .starts_with("https://files.example.test/bucket/users/")
        );
        let (key, _, attachment) = recording.kept.lock().unwrap().last().cloned().unwrap();
        assert_eq!(
            attachment, svg_expected,
            "{key}: only an SVG is asked to be served as a download"
        );
    }
}

async fn the_limits_and_the_order_they_apply_in(f: &Fx) {
    let k = &f.rig;
    // The module's own router, so its limits are the only ones in play.
    let router = k.only(api::storage::routes());
    let send = |body: Vec<u8>| {
        let (router, cookie) = (router.clone(), f.owner.clone());
        async move {
            k.raw(
                &router,
                "POST",
                "/v1/storage/upload",
                Some(&cookie),
                &[("content-type", "application/json")],
                body,
            )
            .await
        }
    };
    let json_of = |data_url: &str| serde_json::to_vec(&upload_body(data_url, None)).unwrap();
    // Empty is "required", before anything about size or storage.
    assert_eq!(send(json_of("")).await.detail(), "dataUrl is required.");
    assert_eq!(
        send(br#"{"folder":"x"}"#.to_vec()).await.detail(),
        "The image is too large.",
        "the pipe judges the length first, as the legacy did"
    );
    // Over 10 MB (as a data URL, 1.4 times that) is refused before storage is even asked about.
    let limit = (10.0_f64 * 1024.0 * 1024.0 * 1.4) as usize;
    let at_limit = format!(
        "data:image/png;base64,{}",
        "A".repeat(limit - "data:image/png;base64,".len())
    );
    let over = format!("{at_limit}A");
    let big = send(json_of(&over)).await;
    assert_eq!(
        (big.status, big.code(), big.detail()),
        (
            StatusCode::PAYLOAD_TOO_LARGE,
            "payload-too-large".into(),
            "File exceeds maximum allowed size.".into()
        )
    );
    // At the limit it is read: here as a base64 text that is no PNG.
    assert_eq!(
        send(json_of(&at_limit)).await.status,
        StatusCode::BAD_REQUEST
    );
    // The pipe's own limit is 15,000,000 characters.
    let pipe_limit = format!(
        "data:image/png;base64,{}",
        "A".repeat(15_000_001 - "data:image/png;base64,".len())
    );
    let pipe = send(json_of(&pipe_limit)).await;
    assert_eq!(
        (pipe.status, pipe.detail()),
        (StatusCode::BAD_REQUEST, "The image is too large.".into())
    );
    // Beyond what the router will read at all it is cut off.
    let enormous = send(vec![b' '; api::storage::UPLOAD_BODY_LIMIT + 1]).await;
    assert_eq!(enormous.status, StatusCode::PAYLOAD_TOO_LARGE);
    // With no store installed the answer is 503, after size and before the picture is looked at.
    let bare = k
        .raw(
            &k.bare(),
            "POST",
            "/v1/storage/upload",
            Some(&f.owner),
            &[("content-type", "application/json")],
            json_of("not a picture"),
        )
        .await;
    assert_eq!(
        (bare.status, bare.code(), bare.detail()),
        (
            StatusCode::SERVICE_UNAVAILABLE,
            "not-set-up".into(),
            "S3 storage is not configured.".into()
        )
    );
    assert!(k.store.keys().is_empty());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_small_routes_end_to_end() {
    let server = TempPostgres::start()
        .await
        .expect("start the throwaway PostgreSQL");
    the_social_buttons_follow_the_configuration();
    the_dev_inbox_is_off_in_production_and_with_a_real_mail_driver();
    let local = tokio::task::LocalSet::new();
    let failed = local
        .run_until(async {
            let mut failed: Vec<&str> = Vec::new();
            macro_rules! case {
                ($name:ident) => {{
                    let f = fixture(&server).await;
                    if tokio::task::spawn_local(async move {
                        #[allow(unused_mut)]
                        let mut f = f;
                        $name(&mut f).await
                    })
                    .await
                    .is_err()
                    {
                        failed.push(stringify!($name));
                    }
                }};
            }
            case!(the_sign_in_methods_are_public);
            case!(the_dev_inbox_answers_only_in_console_development);
            case!(who_reads_the_log);
            case!(the_newest_entries_first_in_the_institutions_own_zone);
            case!(no_more_than_a_page);
            case!(an_entry_stands_or_falls_with_the_change);
            case!(the_log_isolates_on_its_own);
            case!(who_may_upload);
            case!(an_image_is_kept_under_the_persons_own_folder);
            case!(a_picture_is_what_it_says_it_is);
            case!(an_svg_is_served_as_a_download);
            case!(the_limits_and_the_order_they_apply_in);
            failed
        })
        .await;
    assert!(failed.is_empty(), "cases that failed: {failed:?}");
}
