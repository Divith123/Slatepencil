//! The profile routes end to end: a person's own account, the devices signed in as them and their
//! picture, on the real router and SQL as the unprivileged role. Each case repeats something the
//! legacy `tenancy` e2e spec ("what belongs to one account") and the `profile` unit specs promise.

#![allow(
    clippy::case_sensitive_file_extension_comparisons,
    clippy::needless_pass_by_value,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::too_many_lines
)]

#[path = "../support/mod.rs"]
mod support;
#[path = "../kits/workspace/mod.rs"]
mod workspace_kit;

use authz::cookie::{cookie_name, sign_token};
use http::StatusCode;
use persistence::testing::TempPostgres;
use serde_json::{Value, json};
use support::{Reply, SECRET};
use workspace_kit::{A, Kit, Person};

const CHROME_MAC: &str =
    "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/537.36 Chrome/126.0 Safari/537.36";
const SAFARI_IOS: &str = "Mozilla/5.0 (iPhone; CPU iPhone OS 17_0 like Mac OS X) AppleWebKit/605.1.15 Version/17.0 Safari/604.1";

struct Fx {
    kit: Kit,
    me: Person,
    other: Person,
}

async fn fixture(server: &TempPostgres) -> Fx {
    let kit = Kit::new(server).await;
    kit.institution(A, "owner-a").await;
    let me = kit.member(A, "me", "teacher").await;
    let other = kit.member(A, "other", "teacher").await;
    Fx { kit, me, other }
}

fn detail(reply: &Reply) -> &str {
    reply.body["detail"].as_str().unwrap_or_default()
}

fn expect(reply: &Reply, status: u16, sentence: &str) {
    assert_eq!(
        (reply.status.as_u16(), detail(reply)),
        (status, sentence),
        "{}",
        reply.body
    );
}

/// Standard base64, with padding.
fn base64(bytes: &[u8]) -> String {
    const SYMBOLS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::new();
    for chunk in bytes.chunks(3) {
        let n = chunk
            .iter()
            .enumerate()
            .fold(0_u32, |n, (i, b)| n | (u32::from(*b) << (16 - 8 * i)));
        for i in 0..4 {
            if i <= chunk.len() {
                out.push(SYMBOLS[((n >> (18 - 6 * i)) & 63) as usize] as char);
            } else {
                out.push('=');
            }
        }
    }
    out
}

const PNG: [u8; 8] = [137, 80, 78, 71, 13, 10, 26, 10];

fn png(extra: usize) -> String {
    let mut bytes = PNG.to_vec();
    bytes.extend(std::iter::repeat_n(7_u8, extra));
    format!("data:image/png;base64,{}", base64(&bytes))
}

fn jpeg() -> String {
    format!(
        "data:image/jpeg;base64,{}",
        base64(&[0xff, 0xd8, 0xff, 0xe0, 1, 2])
    )
}

/// A second (or third) session of the same person; returns its cookie.
async fn device(
    kit: &Kit,
    user: &str,
    id: &str,
    agent: Option<&str>,
    ip: Option<&str>,
    age: &str,
    expires: &str,
) -> String {
    let token = format!("token-{id}-0123456789abcdef");
    sqlx::query(sqlx::AssertSqlSafe(format!(
        "insert into session (id, expires_at, token, created_at, updated_at, user_id, user_agent, ip_address)
         values ($1, (now() at time zone 'utc') + interval '{expires}', $2,
                 (now() at time zone 'utc') - interval '{age}', (now() at time zone 'utc') - interval '{age}', $3, $4, $5)"
    )))
    .bind(id)
    .bind(&token)
    .bind(user)
    .bind(agent)
    .bind(ip)
    .execute(&kit.world.owner)
    .await
    .unwrap();
    format!(
        "{}={}",
        cookie_name(false),
        sign_token(&token, SECRET).unwrap()
    )
}

async fn the_profile(f: &Fx) {
    let k = &f.kit;
    let reply = k.get("/v1/profile", &f.me).await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    assert_eq!(
        reply.body,
        json!({"id": f.me.user, "name": "Person me", "email": f.me.email, "image": null,
               "theme": "system", "twoFactorEnabled": false, "hasPassword": false})
    );
    // Only a credential with a password counts as one.
    let account = |provider: &'static str, password: Option<&'static str>| {
        let (user, id) = (
            f.me.user.clone(),
            format!("acc-{provider}-{}", password.unwrap_or("none")),
        );
        async move {
            sqlx::query("insert into account (id, account_id, provider_id, user_id, password, created_at, updated_at)
                         values ($1, $1, $2, $3, $4, now(), now())")
                .bind(id).bind(provider).bind(user).bind(password)
                .execute(&k.world.owner).await.unwrap();
        }
    };
    account("google", Some("x")).await;
    account("credential", Some("")).await;
    assert_eq!(k.get("/v1/profile", &f.me).await.body["hasPassword"], false);
    account("credential", Some("salt:key")).await;
    assert_eq!(k.get("/v1/profile", &f.me).await.body["hasPassword"], true);
    // It is theirs whichever institution they are in, or none, and whatever the role.
    let parent = k.member(A, "mother", "guardian").await;
    assert_eq!(
        k.get("/v1/profile", &parent).await.body["id"],
        parent.user.as_str()
    );
    let nobody = k.newcomer("nobody").await;
    assert_eq!(k.get("/v1/profile", &nobody).await.status, 200);
    // Never anyone else's.
    assert_eq!(
        k.get("/v1/profile", &f.other).await.body["id"],
        f.other.user.as_str()
    );
    assert_eq!(k.anonymous("GET", "/v1/profile", None).await.status, 401);
}

async fn the_devices(f: &Fx) {
    let k = &f.kit;
    let old = device(
        k,
        &f.me.user,
        "s-old",
        Some(CHROME_MAC),
        Some("203.0.113.9"),
        "2 days",
        "1 day",
    )
    .await;
    let phone = device(
        k,
        &f.me.user,
        "s-phone",
        Some(SAFARI_IOS),
        None,
        "1 hour",
        "1 day",
    )
    .await;
    device(k, &f.me.user, "s-gone", None, None, "9 days", "-1 hour").await;
    device(
        k,
        &f.other.user,
        "s-gone-too",
        None,
        None,
        "9 days",
        "-1 hour",
    )
    .await;
    let theirs = device(
        k,
        &f.other.user,
        "s-theirs",
        Some(CHROME_MAC),
        None,
        "1 minute",
        "1 day",
    )
    .await;

    let reply = k.get("/v1/profile/devices", &f.me).await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    let ids: Vec<&str> = reply.body["devices"]
        .as_array()
        .unwrap()
        .iter()
        .map(|d| d["id"].as_str().unwrap())
        .collect();
    // The one in use first, then the most recently seen.
    assert_eq!(ids, ["s-me", "s-phone", "s-old"]);
    let devices = &reply.body["devices"];
    assert_eq!(
        (
            devices[0]["current"].as_bool(),
            devices[1]["current"].as_bool()
        ),
        (Some(true), Some(false))
    );
    assert_eq!(devices[0]["label"], "An unknown device");
    assert_eq!(
        (
            devices[1]["label"].as_str(),
            devices[1]["ipAddress"].as_str()
        ),
        (Some("Safari on iOS"), Some(""))
    );
    assert_eq!(
        (
            devices[2]["label"].as_str(),
            devices[2]["ipAddress"].as_str()
        ),
        (Some("Chrome on macOS"), Some("203.0.113.9"))
    );
    assert!(devices[2]["signedInAt"].as_str().unwrap().ends_with('Z'));
    // Sessions that have run out are cleared on the way past, wherever they belong.
    assert_eq!(
        k.count("select count(*) from session where id in ('s-gone', 's-gone-too')")
            .await,
        0
    );
    // Someone else's devices are not listed.
    assert!(!reply.body.to_string().contains("s-theirs"));

    // Signing one out ends it at once.
    assert_eq!(
        k.send("GET", "/v1/profile", Some(&old), &[], None)
            .await
            .status,
        200
    );
    let reply = k.delete("/v1/profile/devices/s-old", &f.me).await;
    assert_eq!(
        (reply.status, reply.body.clone()),
        (StatusCode::OK, json!({"signedOut": true}))
    );
    assert_eq!(
        k.send("GET", "/v1/profile", Some(&old), &[], None)
            .await
            .status,
        401
    );
    expect(
        &k.delete("/v1/profile/devices/s-old", &f.me).await,
        404,
        "That device is already signed out.",
    );
    // Not someone else's, and not by a person who is signed out.
    expect(
        &k.delete("/v1/profile/devices/s-theirs", &f.me).await,
        404,
        "That device is already signed out.",
    );
    assert_eq!(
        k.send("GET", "/v1/profile", Some(&theirs), &[], None)
            .await
            .status,
        200
    );
    assert_eq!(
        k.anonymous("DELETE", "/v1/profile/devices/s-theirs", None)
            .await
            .status,
        401
    );

    // Signing out the others keeps this one and says how many went.
    let tablet = device(
        k,
        &f.me.user,
        "s-tablet",
        Some(SAFARI_IOS),
        None,
        "5 minutes",
        "1 day",
    )
    .await;
    device(
        k,
        &f.me.user,
        "s-gone-again",
        None,
        None,
        "9 days",
        "-1 hour",
    )
    .await;
    let reply = k
        .post("/v1/profile/devices/sign-out-others", &f.me, &json!({}))
        .await;
    assert_eq!(
        (reply.status, reply.body.clone()),
        (StatusCode::OK, json!({"signedOut": 2}))
    );
    for cookie in [&phone, &tablet] {
        assert_eq!(
            k.send("GET", "/v1/profile", Some(cookie), &[], None)
                .await
                .status,
            401
        );
    }
    assert_eq!(k.get("/v1/profile", &f.me).await.status, 200);
    assert_eq!(
        k.count("select count(*) from session where user_id = 'u-me'")
            .await,
        1
    );
    assert_eq!(
        k.count("select count(*) from session where id = 's-theirs'")
            .await,
        1
    );
    assert_eq!(
        k.post("/v1/profile/devices/sign-out-others", &f.me, &json!({}))
            .await
            .body,
        json!({"signedOut": 0})
    );
    assert_eq!(
        k.anonymous(
            "POST",
            "/v1/profile/devices/sign-out-others",
            Some(&json!({}))
        )
        .await
        .status,
        401
    );
    // The one in use may sign itself out too.
    let reply = k.delete("/v1/profile/devices/s-me", &f.me).await;
    assert_eq!(reply.status, 200);
    assert_eq!(k.get("/v1/profile", &f.me).await.status, 401);
}

async fn the_picture(f: &Fx) {
    let k = &f.kit;
    let reply = k
        .post("/v1/profile/picture", &f.me, &json!({"dataUrl": png(4)}))
        .await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    let image = reply.body["image"].as_str().unwrap().to_owned();
    let key = image.strip_prefix("memory://assets/").unwrap().to_owned();
    assert!(
        key.starts_with(&format!("users/{}/avatar/", f.me.user)) && key.ends_with(".png"),
        "{key}"
    );
    assert_eq!(
        k.text(&format!(
            "select image from \"user\" where id = '{}'",
            f.me.user
        ))
        .await,
        image
    );
    assert_eq!(k.store.read(&key).unwrap().1, "image/png");
    assert_eq!(
        k.get("/v1/profile", &f.me).await.body["image"],
        image.as_str()
    );

    // A new picture replaces the old, and the old file goes once the new one is theirs.
    let reply = k
        .post("/v1/profile/picture", &f.me, &json!({"dataUrl": jpeg()}))
        .await;
    let second = reply.body["image"].as_str().unwrap().to_owned();
    assert!(second.ends_with(".jpg") && second != image, "{second}");
    assert_eq!(
        k.store.keys(),
        [second.strip_prefix("memory://assets/").unwrap().to_owned()]
    );

    // Someone else's picture is not touched by mine.
    let theirs = k
        .post("/v1/profile/picture", &f.other, &json!({"dataUrl": png(0)}))
        .await;
    assert_eq!(theirs.status, 200);
    assert_eq!(k.store.keys().len(), 2);
    let reply = k.delete("/v1/profile/picture", &f.me).await;
    assert_eq!(
        (reply.status, reply.body.clone()),
        (StatusCode::OK, json!({"removed": true}))
    );
    assert_eq!(
        k.text(&format!(
            "select image from \"user\" where id = '{}'",
            f.me.user
        ))
        .await,
        ""
    );
    assert_eq!(
        k.store.keys().len(),
        1,
        "only the other person's picture is left"
    );
    assert_eq!(
        k.delete("/v1/profile/picture", &f.me).await.status,
        200,
        "removing none is not an error"
    );
    assert!(
        k.get("/v1/profile", &f.other).await.body["image"]
            .as_str()
            .unwrap()
            .starts_with("memory://assets/users/u-other/")
    );
    assert_eq!(
        k.anonymous("DELETE", "/v1/profile/picture", None)
            .await
            .status,
        401
    );
    assert_eq!(
        k.anonymous(
            "POST",
            "/v1/profile/picture",
            Some(&json!({"dataUrl": png(0)}))
        )
        .await
        .status,
        401
    );
}

async fn a_picture_must_be_a_picture(f: &Fx) {
    let k = &f.kit;
    let send = |body: Value| async move { k.post("/v1/profile/picture", &f.me, &body).await };
    expect(
        &send(json!({"dataUrl": "hello"})).await,
        400,
        "That is not a picture.",
    );
    expect(
        &send(json!({"dataUrl": "data:image/png;base64,iVBOR w0KGgo="})).await,
        400,
        "That is not a picture.",
    );
    expect(
        &send(json!({"dataUrl": "data:image/gif;base64,R0lGODlh"})).await,
        400,
        "Use a PNG, JPEG or WebP picture.",
    );
    expect(
        &send(json!({"dataUrl": "data:image/svg+xml;base64,PHN2Zz4="})).await,
        400,
        "Use a PNG, JPEG or WebP picture.",
    );
    expect(
        &send(json!({"dataUrl": "data:image/png;base64,A"})).await,
        400,
        "That picture is empty.",
    );
    expect(
        &send(json!({"dataUrl": "data:image/png;base64,PGh0bWw+"})).await,
        400,
        "That file is not really a picture.",
    );
    expect(
        &send(json!({"dataUrl": png(1024 * 1024)})).await,
        400,
        "That picture is over 1 MB. Choose a smaller one.",
    );
    expect(
        &send(json!({"dataUrl": "x".repeat(2_000_001)})).await,
        400,
        "That picture is over 1 MB. Choose a smaller one.",
    );
    expect(
        &send(json!({})).await,
        400,
        "That picture is over 1 MB. Choose a smaller one.",
    );
    expect(
        &send(json!({"dataUrl": 5})).await,
        400,
        "That picture is over 1 MB. Choose a smaller one.",
    );
    // Exactly 1 MiB of picture is allowed.
    assert_eq!(
        send(json!({"dataUrl": png(1024 * 1024 - 8)})).await.status,
        200
    );
    k.delete("/v1/profile/picture", &f.me).await;
    assert_eq!(k.store.keys().len(), 0);
    assert_eq!(
        k.text(&format!(
            "select image from \"user\" where id = '{}'",
            f.me.user
        ))
        .await,
        ""
    );
}

async fn without_storage_or_when_it_fails(f: &Fx) {
    let k = &f.kit;
    let reply = k
        .post("/v1/profile/picture", &f.me, &json!({"dataUrl": png(0)}))
        .await;
    assert_eq!(reply.status, 200);
    let kept = k.store.keys();
    // An installation with no bucket answers 503 and changes nothing.
    let bare = k.without_store();
    let reply = bare
        .post("/v1/profile/picture", &f.me, &json!({"dataUrl": png(9)}))
        .await;
    expect(
        &reply,
        503,
        "Pictures need file storage, which this installation does not have set up yet.",
    );
    // A store that refuses the file leaves the person with the picture they had.
    k.store.refuse_puts(true);
    let reply = k
        .post("/v1/profile/picture", &f.me, &json!({"dataUrl": jpeg()}))
        .await;
    assert_eq!(reply.status, 500, "{}", reply.body);
    k.store.refuse_puts(false);
    assert_eq!(k.store.keys(), kept);
    assert!(
        k.text(&format!(
            "select image from \"user\" where id = '{}'",
            f.me.user
        ))
        .await
        .ends_with(".png")
    );
    // A database that refuses the change takes the file back out.
    sqlx::query("alter table \"user\" add constraint refuse_pictures check (image is null or image like '%.png') not valid")
        .execute(&k.world.owner).await.unwrap();
    let reply = k
        .post("/v1/profile/picture", &f.me, &json!({"dataUrl": jpeg()}))
        .await;
    sqlx::query("alter table \"user\" drop constraint refuse_pictures")
        .execute(&k.world.owner)
        .await
        .unwrap();
    assert!(reply.status.as_u16() >= 400, "{}", reply.body);
    assert_eq!(
        k.store.keys(),
        kept,
        "the file stored for the refused change is taken back"
    );
}

async fn the_database_is_down(f: &Fx) {
    let down = f.kit.world.with_closed_pool();
    for (method, path) in [
        ("GET", "/v1/profile"),
        ("GET", "/v1/profile/devices"),
        ("POST", "/v1/profile/devices/sign-out-others"),
    ] {
        let reply = down
            .call(method, path, Some(&f.me.cookie), &[], Some(&json!({})))
            .await;
        assert_eq!(reply.status, 503, "{path}: {}", reply.body);
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn profile_end_to_end() {
    let server = TempPostgres::start()
        .await
        .expect("start the throwaway PostgreSQL");
    let only = std::env::var("ONLY").ok();
    macro_rules! case {
        ($name:ident) => {{
            if only
                .as_deref()
                .is_none_or(|o| stringify!($name).contains(o))
            {
                let f = fixture(&server).await;
                $name(&f).await;
            }
        }};
    }
    case!(the_profile);
    case!(the_devices);
    case!(the_picture);
    case!(a_picture_must_be_a_picture);
    case!(without_storage_or_when_it_fails);
    case!(the_database_is_down);
}
