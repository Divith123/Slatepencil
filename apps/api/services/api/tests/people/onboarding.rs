//! Onboarding end to end: setting an institution up, reading it back, checking an address, adding one
//! more, recording the path an owner sets up on, and throwing an institution away. The real router
//! and SQL on a private PostgreSQL, as the unprivileged role. Each case repeats something the legacy
//! `auth` e2e spec ("onboarding") and the `tenancy` e2e spec promise.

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

use http::StatusCode;
use persistence::testing::TempPostgres;
use serde_json::{Value, json};
use support::{Reply, join_all};
use uuid::Uuid;
use workspace_kit::{A, B, Kit, Person};

struct Fx {
    kit: Kit,
    owner: Person,
    admin: Person,
    parent: Person,
    owner_b: Person,
}

async fn fixture(server: &TempPostgres) -> Fx {
    let kit = Kit::new(server).await;
    let owner = kit.institution(A, "owner-a").await;
    let owner_b = kit.institution(B, "owner-b").await;
    let admin = kit.member(A, "admin", "admin").await;
    let parent = kit.member(A, "parent", "guardian").await;
    Fx {
        kit,
        owner,
        admin,
        parent,
        owner_b,
    }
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

/// Everything the wizard collects, as the legacy e2e spec sent it.
fn wizard(name: &str, slug: &str) -> Value {
    json!({
        "identity": {"name": name, "type": "school", "subdomain": slug, "code": "GW-1",
                     "establishmentYear": "1998", "registration": {"governmentId": "C-1234"}},
        "location": {"countryCode": "IN", "country": "India", "state": "Karnataka", "city": "Bengaluru",
                     "pinCode": "560001", "postalExists": true, "address": "1 Main Road"},
        "people": {"email": "office@example.test", "principalName": "Dr. Anita Rao", "phone": "+91 80 1234"},
        "configuration": {"currency": "INR", "timezone": "Asia/Kolkata", "language": "en",
                          "workingWeek": ["mon", "tue", "wed", "thu", "fri"], "saturdayOff": "second",
                          "dateFormat": "DD/MM/YYYY", "startTime": "08:30", "endTime": "15:30",
                          "absenceAlerts": true},
        "branding": {"primaryColor": "#00689c"},
        "plan": {"planId": "pro", "billingCycle": "annual", "promoCode": "SAVE20"}
    })
}

const PNG_LOGO: &str = "data:image/png;base64,iVBORw0KGgoAAAAA";
const SVG: &str = "data:image/svg+xml,%3Csvg%20xmlns%3D%22http%3A%2F%2Fwww.w3.org%2F2000%2Fsvg%22%20viewBox%3D%220%200%201%201%22%3E%3Crect%20width%3D%221%22%20height%3D%221%22%2F%3E%3C%2Fsvg%3E";

async fn reading_what_was_saved(f: &Fx) {
    let k = &f.kit;
    // Someone who belongs to nothing gets null, not an error.
    let nobody = k.newcomer("nobody").await;
    let reply = k.get("/v1/onboarding", &nobody).await;
    assert_eq!(
        (reply.status, reply.body.clone()),
        (StatusCode::OK, json!({"workspace": null}))
    );
    // Staff see the whole institution but never who founded it.
    sqlx::query("update workspace set plan_id = 'max', promo_code = 'GOLD', admin_contact = 'it@example.test', city = 'Pune', branding = $2 where id = $1")
        .bind(A).bind(json!({"institutionLogo": "https://cdn.example.test/l.png", "loginLogo": null, "primaryColor": "#fff", "reportCardLogo": null, "certificateHeader": null}))
        .execute(&k.world.owner).await.unwrap();
    for who in [&f.owner, &f.admin] {
        let reply = k.get("/v1/onboarding", who).await;
        assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
        let w = &reply.body["workspace"];
        assert_eq!(
            (
                w["id"].as_str(),
                w["planId"].as_str(),
                w["promoCode"].as_str(),
                w["city"].as_str()
            ),
            (Some(A), Some("max"), Some("GOLD"), Some("Pune"))
        );
        assert!(w.get("userId").is_none() && w.get("user_id").is_none());
        assert!(
            w["createdAt"].as_str().unwrap().ends_with('Z')
                && w["updatedAt"].as_str().unwrap().ends_with('Z')
        );
        assert!(
            w["workingWeek"].is_array()
                && w["registration"].is_object()
                && w["setupSource"].is_null()
        );
        assert_eq!(
            w["branding"]["institutionLogo"],
            "https://cdn.example.test/l.png"
        );
    }
    // A parent sees how to reach the school and how it keeps time, and none of its plan or contacts.
    let reply = k.get("/v1/onboarding", &f.parent).await;
    let w = reply.body["workspace"].as_object().unwrap();
    let mut keys: Vec<&str> = w.keys().map(String::as_str).collect();
    keys.sort_unstable();
    assert_eq!(
        keys,
        [
            "address",
            "branding",
            "city",
            "contactEmail",
            "country",
            "countryCode",
            "currency",
            "dateFormat",
            "id",
            "institutionKind",
            "language",
            "name",
            "phone",
            "pinCode",
            "setupSource",
            "state",
            "timezone",
            "type",
            "website"
        ]
    );
    assert_eq!(
        w["branding"],
        json!({"institutionLogo": "https://cdn.example.test/l.png"})
    );
    // Another institution's details are never in this one's answer.
    assert!(
        !k.get("/v1/onboarding", &f.owner)
            .await
            .body
            .to_string()
            .contains(B)
    );
    assert_eq!(k.anonymous("GET", "/v1/onboarding", None).await.status, 401);
}

async fn setting_up_the_first_institution(f: &Fx) {
    let k = &f.kit;
    let founder = k.newcomer("founder").await;
    let reply = k
        .put(
            "/v1/onboarding",
            &founder,
            &wizard("  Greenwood Public School  ", " green-wood "),
        )
        .await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    let w = reply.body["workspace"].clone();
    assert_eq!(w["name"], "Greenwood Public School");
    assert_eq!(w["subdomain"], "green-wood", "trimmed");
    for (field, expected) in [
        ("planId", json!("pro")),
        ("billingCycle", json!("annual")),
        ("promoCode", json!("SAVE20")),
        ("workingWeek", json!(["mon", "tue", "wed", "thu", "fri"])),
        ("saturdayOff", json!("second")),
        ("pinCode", json!("560001")),
        ("postalExists", json!(true)),
        ("currency", json!("INR")),
        ("timezone", json!("Asia/Kolkata")),
        ("dateFormat", json!("DD/MM/YYYY")),
        ("startTime", json!("08:30")),
        ("endTime", json!("15:30")),
        ("absenceAlerts", json!(true)),
        ("contactEmail", json!("office@example.test")),
        ("principalName", json!("Dr. Anita Rao")),
        ("establishmentYear", json!("1998")),
        ("institutionKind", json!("k12")),
        ("setupSource", Value::Null),
    ] {
        assert_eq!(w[&field], expected, "{field}");
    }
    assert_eq!(w["registration"]["governmentId"], "C-1234");
    assert_eq!(
        w["branding"],
        json!({"institutionLogo": null, "loginLogo": null, "primaryColor": "#00689c", "reportCardLogo": null, "certificateHeader": null})
    );
    assert!(w.get("userId").is_none());
    let id = w["id"].as_str().unwrap().to_owned();
    // The founder owns it, works in it from now on, and it is theirs as founder.
    assert_eq!(
        k.text(&format!(
            "select role from workspace_member where workspace_id = '{id}'"
        ))
        .await,
        "owner"
    );
    assert_eq!(
        k.text(&format!("select user_id from workspace where id = '{id}'"))
            .await,
        founder.user
    );
    assert_eq!(
        k.get("/v1/workspace/access", &founder).await.body["role"],
        "owner"
    );
    assert_eq!(
        k.get("/v1/onboarding", &founder).await.body["workspace"]["name"],
        "Greenwood Public School"
    );

    // Saving again updates the same institution.
    let created = w["createdAt"].as_str().unwrap().to_owned();
    let reply = k
        .put(
            "/v1/onboarding",
            &founder,
            &wizard("Greenwood International School", "green-wood"),
        )
        .await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    assert_eq!(reply.body["workspace"]["id"], id.as_str());
    assert_eq!(
        reply.body["workspace"]["name"],
        "Greenwood International School"
    );
    assert_eq!(reply.body["workspace"]["createdAt"], created.as_str());
    assert_eq!(
        k.count("select count(*) from workspace_member where user_id = 'u-founder'")
            .await,
        1
    );
    assert_eq!(
        k.count("select count(*) from workspace where user_id = 'u-founder'")
            .await,
        1
    );
    // What a field does not say takes its default, and long text is cut to the column.
    let reply = k
        .put(
            "/v1/onboarding",
            &founder,
            &json!({
                "identity": {"name": "x".repeat(130), "subdomain": "green-wood"},
                "location": {"countryCode": "IN"},
                "configuration": {"dateFormat": ""}
            }),
        )
        .await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    let w = &reply.body["workspace"];
    assert_eq!(w["name"].as_str().unwrap().len(), 120);
    assert_eq!(
        (
            w["language"].as_str(),
            w["timezone"].as_str(),
            w["currency"].as_str()
        ),
        (Some("en"), Some("UTC"), Some("USD"))
    );
    assert_eq!(
        (
            w["startTime"].as_str(),
            w["endTime"].as_str(),
            w["planId"].as_str()
        ),
        (Some("08:00"), Some("16:00"), Some("free"))
    );
    assert_eq!(
        (
            w["saturdayOff"].as_str(),
            w["billingCycle"].as_str(),
            w["promoCode"].as_str()
        ),
        (Some("none"), Some("monthly"), Some(""))
    );
    assert_eq!(w["dateFormat"], "DD/MM/YYYY");
    assert_eq!(w["absenceAlerts"], false);
    assert_eq!(
        k.anonymous("PUT", "/v1/onboarding", Some(&wizard("X Y", "x-y")))
            .await
            .status,
        401
    );
}

async fn only_the_owner_saves(f: &Fx) {
    let k = &f.kit;
    for (who, label) in [(&f.admin, "admin"), (&f.parent, "parent")] {
        let reply = k
            .put("/v1/onboarding", who, &wizard("Hijacked", "hijack"))
            .await;
        assert_eq!(
            (reply.status.as_u16(), detail(&reply)),
            (403, "Only the owner can set up the workspace."),
            "{label}"
        );
    }
    assert_eq!(
        k.text(&format!("select name from workspace where id = '{A}'"))
            .await,
        format!("Synthetic {A}")
    );
    assert_eq!(
        k.count("select count(*) from workspace where subdomain = 'hijack'")
            .await,
        0
    );
    // The owner of one institution changes that one only.
    let reply = k
        .put("/v1/onboarding", &f.owner_b, &wizard("Bee School", "bee"))
        .await;
    assert_eq!(reply.body["workspace"]["id"], B);
    assert_eq!(
        k.text(&format!("select name from workspace where id = '{A}'"))
            .await,
        format!("Synthetic {A}")
    );
    // A tab that shows another institution than the account works in is refused.
    let reply = k
        .send(
            "PUT",
            "/v1/onboarding",
            Some(&f.owner.cookie),
            &[("x-workspace-id", B)],
            Some(&wizard("Mixed Up", "mixed")),
        )
        .await;
    assert_eq!(
        (reply.status.as_u16(), reply.code()),
        (409, "workspace-changed")
    );
}

async fn what_the_wizard_must_say(f: &Fx) {
    let k = &f.kit;
    let founder = k.newcomer("founder").await;
    let put = |body: Value| {
        let (k, founder) = (k, &founder);
        async move { k.put("/v1/onboarding", founder, &body).await }
    };
    expect(
        &put(json!({"identity": {"name": ""}, "location": {"countryCode": ""}})).await,
        400,
        "Institution name is required. Country is required. Workspace address is required.",
    );
    expect(
        &put(json!({})).await,
        400,
        "Institution name is required. Country is required. Workspace address is required.",
    );
    let mut body = wizard("Good School", "good");
    body["people"]["email"] = json!("not an email");
    expect(&put(body).await, 400, "Contact email is not valid.");
    let mut body = wizard("Good School", "good");
    body["configuration"]["dateFormat"] = json!("DD.MM.YYYY");
    let reply = put(body).await;
    assert_eq!(reply.status, 400);
    assert!(
        detail(&reply).starts_with("Date format must be one of "),
        "{}",
        reply.body
    );
    let mut body = wizard("Good School", "-bad-");
    body["branding"]["primaryColor"] = json!("blue");
    body["plan"]["promoCode"] = json!("a");
    expect(
        &put(body).await,
        400,
        "Workspace address is not a valid label. Brand colour is not a valid hex value. Promo code is not a valid label.",
    );
    let mut body = wizard("Good School", "good");
    body["identity"]["registration"] = json!({"governmentId": "a#b"});
    assert_eq!(put(body).await.status, 400);
    expect(
        &put(json!({"identity": 5})).await,
        400,
        "identity must be an object",
    );
    expect(
        &put(json!({"plan": []})).await,
        400,
        "plan must be an object",
    );
    // The wizard's answers are capped at 600 KB of JSON.
    let mut body = wizard("Good School", "good");
    body["identity"]["notes"] = json!("n".repeat(610 * 1024));
    expect(&put(body).await, 413, "Workspace payload is too large.");
    let mut body = wizard("Good School", "good");
    body["identity"]["notes"] = json!("n".repeat(1024 * 1024 + 1));
    assert_eq!(put(body).await.status, 413);
    assert_eq!(
        k.count("select count(*) from workspace where subdomain = 'good'")
            .await,
        0
    );
    assert_eq!(
        k.count("select count(*) from workspace_member where user_id = 'u-founder'")
            .await,
        0
    );
    // A body that is not JSON is a 400, not a 500.
    let reply = k
        .send(
            "PUT",
            "/v1/onboarding",
            Some(&founder.cookie),
            &[("content-type", "application/json")],
            None,
        )
        .await;
    assert_eq!(reply.status, 400, "{}", reply.body);
}

async fn the_address(f: &Fx) {
    let k = &f.kit;
    let founder = k.newcomer("founder").await;
    sqlx::query("update workspace set subdomain = 'taken' where id = $1")
        .bind(B)
        .execute(&k.world.owner)
        .await
        .unwrap();
    sqlx::query("update workspace set subdomain = 'mine' where id = $1")
        .bind(A)
        .execute(&k.world.owner)
        .await
        .unwrap();
    let free = |who: &Person, query: &'static str| {
        let (k, who) = (k, who.clone());
        async move {
            let reply = k
                .get(&format!("/v1/onboarding/subdomain{query}"), &who)
                .await;
            assert_eq!(reply.status, StatusCode::OK, "{query}: {}", reply.body);
            reply.body["available"].as_bool().unwrap()
        }
    };
    assert!(!free(&founder, "?value=taken").await);
    assert!(free(&founder, "?value=free-one").await);
    assert!(
        free(&founder, "?value=%20Free-One%20").await,
        "trimmed and lower-cased"
    );
    assert!(!free(&founder, "?value=-bad-").await);
    assert!(!free(&founder, "?value=").await);
    assert!(!free(&founder, "").await);
    assert!(!free(&founder, "?value=a_b").await);
    assert!(
        !free(&founder, "?value=Taken").await,
        "case does not make it another address"
    );
    // Setting up again may keep the address you already have; adding one never may.
    assert!(free(&f.owner, "?value=mine").await);
    assert!(!free(&f.owner, "?value=mine&new=1").await);
    assert!(!free(&f.owner, "?value=taken").await);
    assert!(!free(&founder, "?value=mine").await);
    // The query is checked like the legacy checked it.
    let long = "x".repeat(64);
    expect(
        &k.get(&format!("/v1/onboarding/subdomain?value={long}"), &founder)
            .await,
        400,
        "value must be shorter than or equal to 63 characters",
    );
    expect(
        &k.get("/v1/onboarding/subdomain?value=a&new=12345678901", &founder)
            .await,
        400,
        "new must be shorter than or equal to 10 characters",
    );
    assert_eq!(
        k.anonymous("GET", "/v1/onboarding/subdomain?value=a", None)
            .await
            .status,
        401
    );

    // A tab that shows another institution is refused, unless the person is adding one more.
    let both = k.member(A, "both", "owner").await;
    k.enrol(B, &both.user, "owner").await;
    let stale = |query: &'static str| {
        let (k, both) = (k, both.clone());
        async move {
            k.send(
                "GET",
                &format!("/v1/onboarding/subdomain{query}"),
                Some(&both.cookie),
                &[("x-workspace-id", A)],
                None,
            )
            .await
        }
    };
    assert_eq!(stale("?value=free-two").await.status, 409);
    assert_eq!(stale("?value=free-two&new=1").await.status, 200);
    assert_eq!(
        stale("?value=-bad-").await.status,
        200,
        "an address that cannot be one needs no institution"
    );
}

async fn a_taken_address_and_a_race_for_it(f: &Fx) {
    let k = &f.kit;
    sqlx::query("update workspace set subdomain = 'taken' where id = $1")
        .bind(B)
        .execute(&k.world.owner)
        .await
        .unwrap();
    let founder = k.newcomer("founder").await;
    let reply = k
        .put("/v1/onboarding", &founder, &wizard("Late School", "taken"))
        .await;
    assert_eq!(
        (reply.status.as_u16(), reply.code(), detail(&reply)),
        (
            409,
            "address-taken",
            "That workspace address is already taken."
        )
    );
    assert_eq!(
        k.count("select count(*) from workspace where user_id = 'u-founder'")
            .await,
        0
    );
    assert_eq!(
        k.count("select count(*) from workspace_member where user_id = 'u-founder'")
            .await,
        0
    );
    // An owner keeps their own address when saving again, but cannot take another's.
    let reply = k
        .put("/v1/onboarding", &f.owner_b, &wizard("Bee School", "taken"))
        .await;
    assert_eq!(reply.status, 200);
    expect(
        &k.put("/v1/onboarding", &f.owner, &wizard("Aye School", "taken"))
            .await,
        409,
        "That workspace address is already taken.",
    );

    // Two people claim one address at the same moment: one gets it, the other is told, and the loser
    // is left with no institution without an owner.
    let (one, two) = (k.newcomer("one").await, k.newcomer("two").await);
    let results = join_all(2, |n| {
        let who = if n == 0 { one.clone() } else { two.clone() };
        let body = wizard(&format!("School {n}"), "contested");
        async move { k.put("/v1/onboarding", &who, &body).await }
    })
    .await;
    let mut statuses: Vec<u16> = results.iter().map(|r| r.status.as_u16()).collect();
    statuses.sort_unstable();
    assert_eq!(
        statuses,
        [200, 409],
        "{:?}",
        results
            .iter()
            .map(|r| r.body.to_string())
            .collect::<Vec<_>>()
    );
    assert_eq!(
        k.count("select count(*) from workspace where subdomain = 'contested'")
            .await,
        1
    );
    assert_eq!(k.count("select count(*) from workspace w where not exists (select 1 from workspace_member m where m.workspace_id = w.id and m.role = 'owner')").await, 0);
}

async fn the_logos(f: &Fx) {
    let k = &f.kit;
    let founder = k.newcomer("founder").await;
    let with = |logo: &str| {
        let mut body = wizard("Logo School", "logo-school");
        body["branding"]["institutionLogo"] = json!(logo);
        body
    };
    // A refused logo saves nothing.
    for (what, logo) in [
        (
            "markup",
            "data:text/html;base64,PHNjcmlwdD5hbGVydCgxKTwvc2NyaXB0Pg==",
        ),
        ("not the png it claims", "data:image/png;base64,PGh0bWw+"),
        (
            "an svg that runs script",
            "data:image/svg+xml,%3Csvg%3E%3Cscript%3Ealert(1)%3C%2Fscript%3E%3C%2Fsvg%3E",
        ),
        (
            "an svg with a handler",
            "data:image/svg+xml,%3Csvg%20onload%3D%22alert(1)%22%3E%3C%2Fsvg%3E",
        ),
    ] {
        let reply = k.put("/v1/onboarding", &founder, &with(logo)).await;
        assert_eq!(reply.status, 400, "{what}: {}", reply.body);
    }
    expect(
        &k.put("/v1/onboarding", &founder, &with("javascript:alert(1)"))
            .await,
        400,
        "A logo must be an uploaded picture.",
    );
    expect(
        &k.put(
            "/v1/onboarding",
            &founder,
            &with("ftp://example.test/l.png"),
        )
        .await,
        400,
        "A logo must be an uploaded picture.",
    );
    expect(
        &k.put("/v1/onboarding", &founder, &with("https://")).await,
        400,
        "A logo must be an uploaded picture.",
    );
    assert_eq!(
        k.count("select count(*) from workspace where subdomain = 'logo-school'")
            .await,
        0
    );
    assert!(
        k.store.keys().is_empty(),
        "nothing was kept for a refused save"
    );

    // A picture is kept in the store and the address stored; an address kept before stays as it is.
    let reply = k.put("/v1/onboarding", &founder, &with(PNG_LOGO)).await;
    assert_eq!(reply.status, 200, "{}", reply.body);
    let logo = reply.body["workspace"]["branding"]["institutionLogo"]
        .as_str()
        .unwrap()
        .to_owned();
    let key = logo.strip_prefix("memory://assets/").unwrap().to_owned();
    assert!(
        key.starts_with("workspaces/u-founder/institution/") && key.ends_with(".png"),
        "{key}"
    );
    assert_eq!(k.store.read(&key).unwrap().1, "image/png");
    assert_eq!(k.store.keys().len(), 1);
    let reply = k
        .put(
            "/v1/onboarding",
            &founder,
            &with("https://cdn.example.test/logo.png"),
        )
        .await;
    assert_eq!(
        reply.body["workspace"]["branding"]["institutionLogo"],
        "https://cdn.example.test/logo.png"
    );

    // With no bucket set up a plain svg stays where it was sent.
    let bare = k.without_store();
    let reply = bare.put("/v1/onboarding", &founder, &with(SVG)).await;
    assert_eq!(reply.status, 200, "{}", reply.body);
    assert_eq!(reply.body["workspace"]["branding"]["institutionLogo"], SVG);

    // A save that fails after the pictures were stored takes them back.
    let other = k.newcomer("other").await;
    let before = k.store.keys();
    let reply = k
        .put("/v1/onboarding", &other, &{
            let mut body = with(PNG_LOGO);
            body["identity"]["subdomain"] = json!("logo-school");
            body
        })
        .await;
    assert_eq!(reply.status, 409);
    assert_eq!(k.store.keys(), before);
}

async fn adding_one_more(f: &Fx) {
    let k = &f.kit;
    let reply = k
        .post(
            "/v1/workspaces",
            &f.owner,
            &wizard("Second Campus", "second-campus"),
        )
        .await;
    assert_eq!(reply.status, StatusCode::CREATED, "{}", reply.body);
    let id = reply.body["workspace"]["id"].as_str().unwrap().to_owned();
    assert_ne!(id, A);
    assert_eq!(
        k.text(&format!(
            "select role from workspace_member where workspace_id = '{id}' and user_id = '{}'",
            f.owner.user
        ))
        .await,
        "owner"
    );
    // They work in it from now on, and still belong to the first.
    let list = k.get("/v1/workspaces", &f.owner).await;
    let list = list.body["workspaces"].as_array().unwrap();
    assert_eq!(list.len(), 2);
    assert_eq!(
        (list[0]["workspaceId"].as_str(), list[0]["active"].as_bool()),
        (Some(A), Some(false))
    );
    assert_eq!(
        (list[1]["workspaceId"].as_str(), list[1]["active"].as_bool()),
        (Some(id.as_str()), Some(true))
    );
    assert_eq!(
        k.get("/v1/onboarding", &f.owner).await.body["workspace"]["id"],
        id.as_str()
    );
    // The first is untouched, and saving now changes the second.
    assert_eq!(
        k.text(&format!("select name from workspace where id = '{A}'"))
            .await,
        format!("Synthetic {A}")
    );
    let reply = k
        .put(
            "/v1/onboarding",
            &f.owner,
            &wizard("Second Campus North", "second-campus"),
        )
        .await;
    assert_eq!(reply.body["workspace"]["id"], id.as_str());
    // An address taken is taken, including the person's own.
    expect(
        &k.post(
            "/v1/workspaces",
            &f.owner,
            &wizard("Third", "second-campus"),
        )
        .await,
        409,
        "That workspace address is already taken.",
    );
    expect(
        &k.post("/v1/workspaces", &f.owner, &json!({})).await,
        400,
        "Institution name is required. Country is required. Workspace address is required.",
    );
    assert_eq!(k.count("select count(*) from workspace").await, 3);
    // Anyone signed in may set one up, a parent included: it is theirs, not the school's.
    let reply = k
        .post(
            "/v1/workspaces",
            &f.parent,
            &wizard("Mother's Tutoring", "tutoring"),
        )
        .await;
    assert_eq!(reply.status, 201, "{}", reply.body);
    assert_eq!(
        k.get("/v1/workspace/access", &f.parent).await.body["role"],
        "owner"
    );
    assert_eq!(
        k.count(&format!(
            "select count(*) from workspace_member where workspace_id = '{A}' and user_id = '{}'",
            f.parent.user
        ))
        .await,
        1
    );
    assert_eq!(
        k.anonymous("POST", "/v1/workspaces", Some(&wizard("X Y", "x-y")))
            .await
            .status,
        401
    );
    // A tab that still shows the first institution may add another: the account's place is not asked.
    let reply = k
        .send(
            "POST",
            "/v1/workspaces",
            Some(&f.admin.cookie),
            &[("x-workspace-id", B)],
            Some(&wizard("Admin's Own", "admins-own")),
        )
        .await;
    assert_eq!(reply.status, 201, "{}", reply.body);
}

async fn the_path_to_set_up_on(f: &Fx) {
    let k = &f.kit;
    let reply = k
        .post(
            "/v1/onboarding/setup",
            &f.owner,
            &json!({"source": "import"}),
        )
        .await;
    assert_eq!(
        (reply.status, reply.body.clone()),
        (StatusCode::CREATED, json!({"setupSource": "import"}))
    );
    assert_eq!(
        k.text(&format!(
            "select setup_source from workspace where id = '{A}'"
        ))
        .await,
        "import"
    );
    assert_eq!(
        k.get("/v1/onboarding", &f.admin).await.body["workspace"]["setupSource"],
        "import"
    );
    for source in ["migration", "scratch"] {
        assert_eq!(
            k.post("/v1/onboarding/setup", &f.owner, &json!({"source": source}))
                .await
                .body["setupSource"],
            source
        );
    }
    for body in [
        json!({}),
        json!({"source": "Import"}),
        json!({"source": "other"}),
        json!({"source": 5}),
        json!({"source": null}),
    ] {
        expect(
            &k.post("/v1/onboarding/setup", &f.owner, &body).await,
            400,
            "Unknown setup path.",
        );
    }
    assert_eq!(
        k.text(&format!(
            "select setup_source from workspace where id = '{A}'"
        ))
        .await,
        "scratch"
    );
    // Only the person who founded it records the path; a colleague, a parent and a stranger cannot.
    for who in [&f.admin, &f.parent] {
        expect(
            &k.post("/v1/onboarding/setup", who, &json!({"source": "import"}))
                .await,
            404,
            "Finish setting up your institution first.",
        );
    }
    let nobody = k.newcomer("nobody").await;
    expect(
        &k.post(
            "/v1/onboarding/setup",
            &nobody,
            &json!({"source": "import"}),
        )
        .await,
        404,
        "Finish setting up your institution first.",
    );
    // The other institution's founder changes the other institution only.
    assert_eq!(
        k.post(
            "/v1/onboarding/setup",
            &f.owner_b,
            &json!({"source": "import"})
        )
        .await
        .status,
        201
    );
    assert_eq!(
        k.text(&format!(
            "select setup_source from workspace where id = '{A}'"
        ))
        .await,
        "scratch"
    );
    assert_eq!(
        k.anonymous(
            "POST",
            "/v1/onboarding/setup",
            Some(&json!({"source": "import"}))
        )
        .await
        .status,
        401
    );
}

async fn throwing_an_institution_away(f: &Fx) {
    let k = &f.kit;
    let name = format!("Synthetic {A}");
    k.student_in(A).await;
    sqlx::query("insert into workspace_invitation (id, workspace_id, email, role, token_hash, expires_at) values ($1, $2, 'x@example.test', 'staff', 'hash-1', now() + interval '1 day')")
        .bind(Uuid::new_v4().to_string()).bind(A).execute(&k.world.owner).await.unwrap();
    sqlx::query("insert into security_event (id, workspace_id, kind, summary, actor_name) values ($1, $2, 'member.joined', 'x', 'y')")
        .bind(Uuid::new_v4().to_string()).bind(A).execute(&k.world.owner).await.unwrap();
    k.student_in(B).await;
    let delete = |who: &Person, body: Value| {
        let (k, who) = (k, who.clone());
        async move {
            k.send(
                "DELETE",
                "/v1/onboarding",
                Some(&who.cookie),
                &[],
                Some(&body),
            )
            .await
        }
    };
    // Not by a colleague or a parent, not without the name, not with a wrong one.
    for who in [&f.admin, &f.parent] {
        expect(
            &delete(who, json!({"confirm": name})).await,
            403,
            "Only the owner can delete the institution.",
        );
    }
    let nobody = k.newcomer("nobody").await;
    expect(
        &delete(&nobody, json!({"confirm": name})).await,
        404,
        "There is no institution to delete.",
    );
    for body in [
        json!({}),
        json!({"confirm": ""}),
        json!({"confirm": "Synthetic"}),
        json!({"confirm": name.to_lowercase()}),
        json!({"confirm": null}),
    ] {
        expect(
            &delete(&f.owner, body).await,
            400,
            "Type the institution's name exactly to delete it.",
        );
    }
    expect(
        &delete(&f.owner, json!({"confirm": 5})).await,
        400,
        "confirm must be shorter than or equal to 200 characters",
    );
    expect(
        &delete(&f.owner, json!({"confirm": "x".repeat(201)})).await,
        400,
        "confirm must be shorter than or equal to 200 characters",
    );
    assert_eq!(
        k.count(&format!("select count(*) from workspace where id = '{A}'"))
            .await,
        1
    );
    assert_eq!(
        k.anonymous("DELETE", "/v1/onboarding", Some(&json!({"confirm": name})))
            .await
            .status,
        401
    );
    // The other institution's owner cannot reach this one with this one's name.
    expect(
        &delete(&f.owner_b, json!({"confirm": name})).await,
        400,
        "Type the institution's name exactly to delete it.",
    );

    // With the name, spaces around it ignored, it all goes: members, invitations, records, log.
    let reply = delete(&f.owner, json!({"confirm": format!("  {name}  ")})).await;
    assert_eq!(
        (reply.status, reply.body.clone()),
        (StatusCode::OK, json!({"status": "ok"}))
    );
    for table in [
        "workspace",
        "workspace_member",
        "workspace_invitation",
        "security_event",
        "student",
        "school_class",
    ] {
        let column = if table == "workspace" {
            "id"
        } else {
            "workspace_id"
        };
        assert_eq!(
            k.count(&format!(
                "select count(*) from {table} where {column} = '{A}'"
            ))
            .await,
            0,
            "{table}"
        );
    }
    assert_eq!(
        k.get("/v1/onboarding", &f.admin).await.body,
        json!({"workspace": null})
    );
    // The other institution is whole.
    assert_eq!(
        k.count(&format!(
            "select count(*) from workspace_member where workspace_id = '{B}'"
        ))
        .await,
        1
    );
    assert_eq!(
        k.count(&format!(
            "select count(*) from student where workspace_id = '{B}'"
        ))
        .await,
        1
    );
    assert_eq!(k.get("/v1/onboarding", &f.owner_b).await.status, 200);
    expect(
        &delete(&f.owner, json!({"confirm": name})).await,
        404,
        "There is no institution to delete.",
    );
}

async fn two_discards_at_once(f: &Fx) {
    let k = &f.kit;
    let name = format!("Synthetic {A}");
    let results = join_all(2, |_| {
        let (owner, body) = (f.owner.clone(), json!({"confirm": name}));
        async move {
            k.send(
                "DELETE",
                "/v1/onboarding",
                Some(&owner.cookie),
                &[],
                Some(&body),
            )
            .await
        }
    })
    .await;
    let mut statuses: Vec<u16> = results.iter().map(|r| r.status.as_u16()).collect();
    statuses.sort_unstable();
    assert_eq!(
        statuses,
        [200, 404],
        "{:?}",
        results
            .iter()
            .map(|r| r.body.to_string())
            .collect::<Vec<_>>()
    );
    assert_eq!(
        k.count(&format!("select count(*) from workspace where id = '{A}'"))
            .await,
        0
    );
}

async fn a_failure_leaves_nothing_behind(f: &Fx) {
    let k = &f.kit;
    let founder = k.newcomer("founder").await;
    // The owner's membership cannot be written: no institution, and no stored picture either.
    sqlx::query("alter table workspace_member add constraint refuse_owners check (role <> 'owner') not valid")
        .execute(&k.world.owner).await.unwrap();
    let mut body = wizard("Doomed School", "doomed");
    body["branding"]["institutionLogo"] = json!(PNG_LOGO);
    let reply = k.put("/v1/onboarding", &founder, &body).await;
    let again = k.post("/v1/workspaces", &founder, &body).await;
    sqlx::query("alter table workspace_member drop constraint refuse_owners")
        .execute(&k.world.owner)
        .await
        .unwrap();
    assert!(
        reply.status.as_u16() >= 400 && again.status.as_u16() >= 400,
        "{} {}",
        reply.body,
        again.body
    );
    assert_eq!(
        k.count("select count(*) from workspace where subdomain = 'doomed'")
            .await,
        0
    );
    assert!(
        k.store.keys().is_empty(),
        "the picture stored for a save that failed is taken back"
    );
    // And once the database can write it, the same request works.
    assert_eq!(k.put("/v1/onboarding", &founder, &body).await.status, 200);
}

async fn a_signed_out_person_reaches_nothing(f: &Fx) {
    let k = &f.kit;
    for (method, path) in [
        ("GET", "/v1/onboarding"),
        ("PUT", "/v1/onboarding"),
        ("DELETE", "/v1/onboarding"),
        ("POST", "/v1/onboarding/setup"),
        ("GET", "/v1/onboarding/subdomain?value=x"),
    ] {
        assert_eq!(
            k.anonymous(method, path, Some(&json!({}))).await.status,
            401,
            "{method} {path}"
        );
    }
    let down = k.world.with_closed_pool();
    let reply = down
        .call("GET", "/v1/onboarding", Some(&f.owner.cookie), &[], None)
        .await;
    assert_eq!(reply.status, 503, "{}", reply.body);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn onboarding_end_to_end() {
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
    case!(reading_what_was_saved);
    case!(setting_up_the_first_institution);
    case!(only_the_owner_saves);
    case!(what_the_wizard_must_say);
    case!(the_address);
    case!(a_taken_address_and_a_race_for_it);
    case!(the_logos);
    case!(adding_one_more);
    case!(the_path_to_set_up_on);
    case!(throwing_an_institution_away);
    case!(two_discards_at_once);
    case!(a_failure_leaves_nothing_behind);
    case!(a_signed_out_person_reaches_nothing);
}
