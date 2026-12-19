//! The sync API end to end: the real router and SQL on a private PostgreSQL, as the unprivileged
//! role. Cursors are bound to a person, a view and their authority; operations are applied once and
//! answered the same way again; money never rides on a device.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::too_many_lines
)]

#[path = "../kits/academic/mod.rs"]
mod academics;
#[path = "../support/mod.rs"]
mod support;

use academics::{A, B, class, day, learner, put, rls, section};
use http::StatusCode;
use persistence::testing::TempPostgres;
use serde_json::{Value, json};
use sqlx::Executor;
use support::World;

struct Fx {
    w: World,
    teacher: String,
    teacher_2: String,
    owner_b: String,
    class: String,
    section: String,
    kids: Vec<String>,
    today: String,
}

async fn fixture(server: &TempPostgres) -> Fx {
    let w = World::new(server).await;
    rls(&w).await;
    sqlx::raw_sql(include_str!(
        "../../../../crates/persistence/rls/parts/platform/sync.sql"
    ))
    .execute(&w.owner)
    .await
    .unwrap();
    let (founder_a, _) = w.person("founder-a").await;
    let (founder_b, owner_b) = w.person("founder-b").await;
    w.workspace(A, &founder_a).await;
    w.workspace(B, &founder_b).await;
    w.member(B, &founder_b, "owner").await;
    let (_, teacher) = w.staff_member(A, "teacher", "teacher").await;
    let (_, teacher_2) = w.staff_member(A, "teacher2", "teacher").await;
    let class = class(&w, A, 1, "Class 5", 0).await;
    let section = section(&w, &class, 1, "A").await;
    let mut kids = Vec::new();
    for (n, first) in [(1, "Asha"), (2, "Bala")] {
        kids.push(learner(&w, A, n, first, &class, Some(&section)).await);
    }
    let today = day(&w, 0).await;
    Fx {
        w,
        teacher,
        teacher_2,
        owner_b,
        class,
        section,
        kids,
        today,
    }
}

fn operation(f: &Fx, id: &str, status: &str, base: &Value) -> Value {
    json!({
        "opId": id,
        "kind": "attendance.mark.batch.v1",
        "institutionId": A,
        "resourceId": format!("{}:{}", f.class, f.section),
        "baseVersion": base,
        "clientSequence": 1,
        "dependsOn": [],
        "payload": {
            "date": f.today, "classId": f.class, "sectionId": f.section,
            "entries": [{"studentId": f.kids[0], "status": status}],
        },
    })
}

async fn submit(f: &Fx, cookie: &str, operations: &[Value]) -> Value {
    let r =
        f.w.post(
            "/v1/sync/operations",
            cookie,
            &json!({ "operations": operations }),
        )
        .await;
    assert_eq!(r.status, StatusCode::OK, "{}", r.body);
    r.body["receipts"].clone()
}

#[tokio::test]
async fn sync_api() {
    let server = TempPostgres::start().await.unwrap();
    let f = fixture(&server).await;
    a_device_downloads_its_roster_and_nobody_elses(&f).await;
    cursors_belong_to_one_person_and_view(&f).await;
    operations_are_applied_once(&f).await;
    money_unknown_and_foreign_operations_are_refused(&f).await;
    changes_carry_the_register_it_wrote(&f).await;
    push_tokens_belong_to_their_owner(&f).await;
}

async fn a_device_downloads_its_roster_and_nobody_elses(f: &Fx) {
    let r =
        f.w.get("/v1/sync/bootstrap?view=attendance.roster", &f.teacher)
            .await;
    assert_eq!(r.status, StatusCode::OK, "{}", r.body);
    let rosters = r.body["items"].as_array().unwrap();
    assert_eq!(rosters.len(), 1);
    assert_eq!(
        rosters[0]["payload"]["students"].as_array().unwrap().len(),
        2
    );
    assert!(r.body["cursor"].is_string() && r.body["hasMore"] == json!(false));
    // The other institution's owner sees none of it, and a view nobody defined is refused.
    let other =
        f.w.get("/v1/sync/bootstrap?view=attendance.roster", &f.owner_b)
            .await;
    assert_eq!(other.body["items"].as_array().unwrap().len(), 0);
    assert_eq!(
        f.w.get("/v1/sync/bootstrap?view=everything", &f.teacher)
            .await
            .status,
        StatusCode::BAD_REQUEST
    );
    assert_eq!(
        f.w.get("/v1/sync/bootstrap?view=attendance.roster", "garbage")
            .await
            .status,
        StatusCode::UNAUTHORIZED
    );
}

async fn cursors_belong_to_one_person_and_view(f: &Fx) {
    let boot =
        f.w.get("/v1/sync/bootstrap?view=attendance.roster", &f.teacher)
            .await;
    let cursor = boot.body["cursor"].as_str().unwrap();
    let path = |view: &str| format!("/v1/sync/changes?view={view}&cursor={cursor}");
    assert_eq!(
        f.w.get(&path("attendance.roster"), &f.teacher).await.status,
        StatusCode::OK
    );
    for (cookie, view) in [
        (&f.teacher_2, "attendance.roster"),
        (&f.owner_b, "attendance.roster"),
        (&f.teacher, "notices"),
    ] {
        let r = f.w.get(&path(view), cookie).await;
        assert_eq!(r.status, StatusCode::CONFLICT, "{}", r.body);
        assert_eq!(r.code(), "cursor_invalid");
    }
    let forged = format!("/v1/sync/changes?view=attendance.roster&cursor={cursor}x");
    assert_eq!(f.w.get(&forged, &f.teacher).await.code(), "cursor_invalid");
}

async fn operations_are_applied_once(f: &Fx) {
    let first = submit(
        f,
        &f.teacher,
        &[operation(f, "op-attendance-1", "present", &json!(0))],
    )
    .await;
    assert_eq!(first[0]["outcome"], "accepted", "{first}");
    assert_eq!(first[0]["replayed"], false);
    let again = submit(
        f,
        &f.teacher,
        &[operation(f, "op-attendance-1", "present", &json!(0))],
    )
    .await;
    assert_eq!(again[0]["outcome"], "accepted");
    assert_eq!(again[0]["replayed"], true);
    assert_eq!(
        f.w.count("select count(*) from operation_receipt where op_id = 'op-attendance-1'")
            .await,
        1
    );
    // The same id with other content is a conflict, never a second application.
    let reused = submit(
        f,
        &f.teacher,
        &[operation(f, "op-attendance-1", "absent", &json!(0))],
    )
    .await;
    assert_eq!(reused[0]["outcome"], "conflict");
    assert_eq!(reused[0]["detail"]["code"], "op_id_reused");
    // A device that read an older register gets a conflict and the version to rebase on.
    let stale = submit(
        f,
        &f.teacher,
        &[operation(f, "op-attendance-2", "late", &json!(0))],
    )
    .await;
    assert_eq!(stale[0]["outcome"], "conflict", "{stale}");
    assert_eq!(stale[0]["detail"]["code"], "register-changed");
    // The receipt can be read back by id.
    let receipt =
        f.w.get("/v1/sync/operations/op-attendance-1", &f.teacher)
            .await;
    assert_eq!(receipt.body["outcome"], "accepted");
    assert_eq!(
        f.w.get("/v1/sync/operations/never-sent-1", &f.teacher)
            .await
            .status,
        StatusCode::NOT_FOUND
    );
    // Another institution's person cannot read it.
    assert_eq!(
        f.w.get("/v1/sync/operations/op-attendance-1", &f.owner_b)
            .await
            .status,
        StatusCode::NOT_FOUND
    );
}

async fn money_unknown_and_foreign_operations_are_refused(f: &Fx) {
    let mut fee = operation(f, "op-fee-0001", "present", &json!(null));
    fee["kind"] = json!("fees.payment.record.v1");
    let mut unknown = operation(f, "op-unknown-1", "present", &json!(null));
    unknown["kind"] = json!("teleport.v1");
    let mut foreign = operation(f, "op-foreign-1", "present", &json!(null));
    foreign["institutionId"] = json!(B);
    let mut dependent = operation(f, "op-dependent-1", "present", &json!(null));
    dependent["dependsOn"] = json!(["op-fee-0001"]);
    dependent["clientSequence"] = json!(9);
    let receipts = submit(f, &f.teacher, &[fee, unknown, foreign, dependent]).await;
    let codes: Vec<&str> = receipts
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r["detail"]["code"].as_str().unwrap())
        .collect();
    assert_eq!(
        codes,
        [
            "offline_not_allowed",
            "unknown_operation",
            "institution_mismatch",
            "dependency_failed"
        ]
    );
    assert_eq!(f.w.count("select count(*) from fee_payment").await, 0);
    let empty =
        f.w.post(
            "/v1/sync/operations",
            &f.teacher,
            &json!({ "operations": [] }),
        )
        .await;
    assert_eq!(empty.status, StatusCode::BAD_REQUEST);
}

async fn changes_carry_the_register_it_wrote(f: &Fx) {
    let boot =
        f.w.get("/v1/sync/bootstrap?view=attendance.roster", &f.teacher)
            .await;
    // The register was taken by the operation above: the roster now names its revision.
    assert!(
        boot.body["items"][0]["revision"].as_i64().unwrap() >= 1,
        "{}",
        boot.body
    );
    let cursor = boot.body["cursor"].as_str().unwrap();
    let before =
        f.w.get(
            &format!("/v1/sync/changes?view=attendance.roster&cursor={cursor}"),
            &f.teacher,
        )
        .await;
    assert_eq!(before.body["changes"].as_array().unwrap().len(), 0);
    let r = put(
        &f.w,
        "/v1/attendance/register",
        &f.teacher,
        &json!({
            "date": f.today, "classId": f.class, "sectionId": f.section,
            "entries": [{"studentId": f.kids[1], "status": "present"}],
            "reason": "second child",
        }),
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{}", r.body);
    let after =
        f.w.get(
            &format!("/v1/sync/changes?view=attendance.roster&cursor={cursor}"),
            &f.teacher,
        )
        .await;
    let changes = after.body["changes"].as_array().unwrap();
    assert_eq!(changes.len(), 1, "{}", after.body);
    assert_eq!(changes[0]["change"], "upsert");
    assert_eq!(changes[0]["resourceType"], "register");
    // Unpublishing or deleting a notice is a tombstone.
    f.w.owner.execute(sqlx::AssertSqlSafe(format!(
        "insert into notice (id, workspace_id, title, audience, published_at) values ('n-1', '{A}', 'Closed', 'all', now())"
    ))).await.unwrap();
    f.w.owner
        .execute(sqlx::AssertSqlSafe(format!(
            "delete from notice where id = 'n-1' and workspace_id = '{A}'"
        )))
        .await
        .unwrap();
    let notices = f.w.get("/v1/sync/bootstrap?view=notices", &f.teacher).await;
    assert_eq!(notices.body["items"].as_array().unwrap().len(), 0);
    let log: Vec<String> =
        sqlx::query_scalar("select change from sync_change where view = 'notices' order by seq")
            .fetch_all(&f.w.owner)
            .await
            .unwrap();
    assert_eq!(log, ["upsert", "tombstone"]);
}

async fn push_tokens_belong_to_their_owner(f: &Fx) {
    let body =
        json!({"installationId": "install-teacher-1", "platform": "fcm", "token": "token-one"});
    assert_eq!(
        put(&f.w, "/v1/devices/push-token", &f.teacher, &body)
            .await
            .status,
        StatusCode::NO_CONTENT
    );
    let moved =
        json!({"installationId": "install-teacher-1", "platform": "fcm", "token": "token-two"});
    put(&f.w, "/v1/devices/push-token", &f.teacher, &moved).await;
    assert_eq!(
        f.w.count("select count(*) from push_token where revoked_at is null")
            .await,
        1
    );
    let bad = json!({"installationId": "x", "platform": "sms", "token": ""});
    assert_eq!(
        put(&f.w, "/v1/devices/push-token", &f.teacher, &bad)
            .await
            .status,
        StatusCode::BAD_REQUEST
    );
    // Someone else's install is not found; the owner's revoke works once.
    assert_eq!(
        f.w.delete("/v1/devices/push-token/install-teacher-1", &f.teacher_2)
            .await
            .status,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        f.w.delete("/v1/devices/push-token/install-teacher-1", &f.teacher)
            .await
            .status,
        StatusCode::NO_CONTENT
    );
    assert_eq!(
        f.w.delete("/v1/devices/push-token/install-teacher-1", &f.teacher)
            .await
            .status,
        StatusCode::NOT_FOUND
    );
}
