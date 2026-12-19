//! Approval workflows end to end: the real router and SQL on a private PostgreSQL, as the
//! unprivileged role. Each case mirrors something `workflows.e2e-spec.ts` promises: flows that are
//! tried before they are switched on, requests that keep the route they started on, steps decided
//! once and by the right people only, nobody approving their own request or two steps of it, and
//! escalation that is bounded and the same however many times it is run.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::too_many_lines
)]

#[path = "../support/mod.rs"]
mod support;

use axum::body::Body;
use http::{Request, StatusCode};
use http_body_util::BodyExt;
use persistence::testing::TempPostgres;
use serde_json::{Value, json};
use support::{Reply, World};
use tower::ServiceExt;

const A: &str = "w-aaaaaaaa";
const B: &str = "w-bbbbbbbb";
const RLS: [&str; 2] = [
    include_str!("../../../../crates/persistence/rls/parts/comms/workflows.sql"),
    include_str!("../../../../crates/persistence/rls/parts/platform/integrations.sql"),
];

struct Person {
    member: String,
    cookie: String,
}

struct Fx {
    world: World,
    owner: Person,
    admin: Person,
    other_admin: Person,
    teacher: Person,
    other_teacher: Person,
    desk: Person,
    guardian: Person,
    owner_b: Person,
}

async fn person(world: &World, workspace: &str, label: &str, role: &str) -> Person {
    let (member, cookie) = world.staff_member(workspace, label, role).await;
    Person { member, cookie }
}

async fn fixture(server: &TempPostgres) -> Fx {
    let world = World::new(server).await;
    for part in RLS {
        sqlx::raw_sql(part).execute(&world.owner).await.unwrap();
    }
    let (founder_a, owner_cookie) = world.person("founder-a").await;
    world.workspace(A, &founder_a).await;
    let owner_member = world.member(A, &founder_a, "owner").await;
    let (founder_b, owner_b_cookie) = world.person("founder-b").await;
    world.workspace(B, &founder_b).await;
    let owner_b_member = world.member(B, &founder_b, "owner").await;
    Fx {
        owner: Person {
            member: owner_member,
            cookie: owner_cookie,
        },
        admin: person(&world, A, "admin", "admin").await,
        other_admin: person(&world, A, "admin2", "admin").await,
        teacher: person(&world, A, "teacher", "teacher").await,
        other_teacher: person(&world, A, "teacher2", "teacher").await,
        desk: person(&world, A, "desk", "front-desk").await,
        guardian: person(&world, A, "guardian", "guardian").await,
        owner_b: Person {
            member: owner_b_member,
            cookie: owner_b_cookie,
        },
        world,
    }
}

async fn put(world: &World, path: &str, cookie: &str, body: &Value) -> Reply {
    let request = Request::builder()
        .method("PUT")
        .uri(path)
        .header("cookie", cookie)
        .header("content-type", "application/json")
        .body(Body::from(serde_json::to_vec(body).unwrap()))
        .unwrap();
    let response = world.router.clone().oneshot(request).await.unwrap();
    let (parts, body) = response.into_parts();
    let bytes = body.collect().await.unwrap().to_bytes();
    Reply {
        status: parts.status,
        headers: parts.headers,
        body: serde_json::from_slice(&bytes).unwrap_or(Value::Null),
    }
}

fn trip() -> Value {
    json!({
        "name": "Trip approval", "description": "", "askAmount": true,
        "escalateAfterHours": 24, "escalateRole": "owner", "escalateMemberId": null,
        "steps": [
            {"name": "Head of department", "roles": ["teacher"], "memberIds": [], "appliesFromAmount": 0},
            {"name": "Principal", "roles": ["admin"], "memberIds": [], "appliesFromAmount": 10000},
        ],
    })
}

/// A flow that is switched on.
async fn live_trip(f: &Fx) -> String {
    let made = f
        .world
        .post("/v1/workflows/flows", &f.admin.cookie, &trip())
        .await;
    assert_eq!(made.status, StatusCode::CREATED, "{}", made.body);
    let id = made.body["flow"]["id"].as_str().unwrap().to_owned();
    let on = f
        .world
        .post(
            &format!("/v1/workflows/flows/{id}/activate"),
            &f.admin.cookie,
            &json!({}),
        )
        .await;
    assert_eq!(on.status, StatusCode::OK, "{}", on.body);
    id
}

async fn ask(f: &Fx, flow: &str, amount: i64) -> String {
    let started = f
        .world
        .post(
            "/v1/approvals",
            &f.desk.cookie,
            &json!({"flowId": flow, "title": "School trip", "amount": amount}),
        )
        .await;
    assert_eq!(started.status, StatusCode::CREATED, "{}", started.body);
    started.body["case"]["id"].as_str().unwrap().to_owned()
}

async fn decide(f: &Fx, who: &Person, case: &str, body: &Value) -> Reply {
    f.world
        .post(&format!("/v1/approvals/{case}/decision"), &who.cookie, body)
        .await
}

async fn count(f: &Fx, sql: &str) -> i64 {
    f.world.count(sql).await
}

fn said(reply: &Reply) -> &str {
    reply.body["detail"].as_str().unwrap_or_default()
}

async fn who_may_do_what(f: &Fx) {
    let w = &f.world;
    for reply in [
        w.get("/v1/workflows/flows", &f.teacher.cookie).await,
        w.get("/v1/workflows/cases", &f.desk.cookie).await,
        w.post("/v1/workflows/flows", &f.teacher.cookie, &trip())
            .await,
        w.post(
            "/v1/workflows/flows/simulate",
            &f.teacher.cookie,
            &json!({}),
        )
        .await,
    ] {
        assert_eq!(
            reply.status,
            StatusCode::FORBIDDEN,
            "settings are for those who run the institution"
        );
    }
    for path in ["/v1/approvals", "/v1/approvals/flows"] {
        assert_eq!(
            w.get(path, &f.desk.cookie).await.status,
            StatusCode::OK,
            "{path} is for any member of staff"
        );
        assert_eq!(
            w.get(path, &f.guardian.cookie).await.status,
            StatusCode::FORBIDDEN,
            "{path} is not for a parent"
        );
        assert_eq!(
            w.call("GET", path, None, &[], None).await.status,
            StatusCode::UNAUTHORIZED
        );
    }
}

async fn defining_a_flow(f: &Fx) {
    let w = &f.world;
    let made = w
        .post("/v1/workflows/flows", &f.admin.cookie, &trip())
        .await;
    assert_eq!(made.status, StatusCode::CREATED);
    assert_eq!(
        (
            made.body["flow"]["active"].clone(),
            made.body["flow"]["cases"].clone()
        ),
        (json!(false), json!(0))
    );
    assert_eq!(made.body["flow"]["steps"][1]["appliesFromAmount"], 10000);
    let id = made.body["flow"]["id"].as_str().unwrap().to_owned();
    for (change, said_so) in [
        (json!({"name": " "}), "Give the flow a name."),
        (json!({"steps": []}), "Add at least one step."),
        (
            json!({"steps": [{"name": "x", "roles": ["teacher"], "memberIds": [], "appliesFromAmount": 5}]}),
            "The first step has to apply to every request.",
        ),
        (
            json!({"escalateAfterHours": 24, "escalateRole": null}),
            "Say who a waiting step is escalated to.",
        ),
        (
            json!({"steps": [{"name": "x", "roles": ["wizard"], "memberIds": [], "appliesFromAmount": 0}]}),
            "One of those roles does not exist.",
        ),
    ] {
        let mut body = trip();
        body["name"] = json!("Other");
        for (k, v) in change.as_object().unwrap() {
            body[k] = v.clone();
        }
        let reply = w.post("/v1/workflows/flows", &f.admin.cookie, &body).await;
        assert_eq!(
            (reply.status, said(&reply)),
            (StatusCode::BAD_REQUEST, said_so)
        );
    }
    let twice = w
        .post("/v1/workflows/flows", &f.admin.cookie, &trip())
        .await;
    assert_eq!(
        (twice.status, said(&twice)),
        (
            StatusCode::CONFLICT,
            "There is already a flow with that name."
        )
    );
    // Names only people of its own institution.
    let mut body = trip();
    body["name"] = json!("Elsewhere");
    body["steps"][0]["memberIds"] = json!([f.owner_b.member]);
    let reply = w.post("/v1/workflows/flows", &f.admin.cookie, &body).await;
    assert_eq!(
        (reply.status, said(&reply)),
        (StatusCode::NOT_FOUND, "One of those people was not found.")
    );
    // Switching on needs someone for every step.
    let mut lonely = trip();
    lonely["name"] = json!("Lonely");
    lonely["steps"][1]["roles"] = json!(["accountant"]);
    let lonely = w
        .post("/v1/workflows/flows", &f.admin.cookie, &lonely)
        .await
        .body["flow"]["id"]
        .as_str()
        .unwrap()
        .to_owned();
    let reply = w
        .post(
            &format!("/v1/workflows/flows/{lonely}/activate"),
            &f.admin.cookie,
            &json!({}),
        )
        .await;
    assert_eq!(
        (reply.status, said(&reply)),
        (
            StatusCode::CONFLICT,
            "No one holds the role or is named for step 2."
        )
    );
    // A change to part of a flow lays over the rest.
    let changed = put(
        w,
        &format!("/v1/workflows/flows/{id}"),
        &f.admin.cookie,
        &json!({"description": "For trips"}),
    )
    .await;
    assert_eq!(
        (
            changed.status,
            changed.body["flow"]["description"].clone(),
            changed.body["flow"]["name"].clone()
        ),
        (StatusCode::OK, json!("For trips"), json!("Trip approval"))
    );
    // Removing a flow nobody has used; keeping one that was used.
    assert_eq!(
        w.delete(&format!("/v1/workflows/flows/{lonely}"), &f.admin.cookie)
            .await
            .status,
        StatusCode::NO_CONTENT
    );
    w.post(
        &format!("/v1/workflows/flows/{id}/activate"),
        &f.admin.cookie,
        &json!({}),
    )
    .await;
    ask(f, &id, 500).await;
    let kept = w
        .delete(&format!("/v1/workflows/flows/{id}"), &f.admin.cookie)
        .await;
    assert_eq!(
        (kept.status, said(&kept)),
        (
            StatusCode::CONFLICT,
            "Requests were made on it, so it is kept. Pause it instead."
        )
    );
    let paused = w
        .post(
            &format!("/v1/workflows/flows/{id}/pause"),
            &f.admin.cookie,
            &json!({}),
        )
        .await;
    assert_eq!(paused.body["flow"]["active"], false);
    assert_eq!(paused.body["flow"]["cases"], 1);
    // Another institution's admin finds nothing.
    let b = w
        .get(&format!("/v1/workflows/flows/{id}"), &f.owner_b.cookie)
        .await;
    assert_eq!(b.status, StatusCode::NOT_FOUND);
}

async fn trying_a_flow(f: &Fx) {
    let w = &f.world;
    let made = w
        .post("/v1/workflows/flows", &f.admin.cookie, &trip())
        .await;
    assert_eq!(made.status, StatusCode::CREATED, "{}", made.body);
    let saved = made.body["flow"]["id"].as_str().unwrap().to_owned();
    let tried = w
        .post(
            &format!("/v1/workflows/flows/{saved}/simulate"),
            &f.admin.cookie,
            &json!({"amount": 20000, "requesterId": f.desk.member}),
        )
        .await;
    assert_eq!(tried.status, StatusCode::OK, "{}", tried.body);
    let steps = tried.body["simulation"]["steps"].as_array().unwrap();
    assert_eq!(steps.len(), 2);
    assert_eq!(steps[0]["approvers"].as_array().unwrap().len(), 2);
    assert_eq!(tried.body["simulation"]["escalation"]["afterHours"], 24);
    let small = w
        .post(
            &format!("/v1/workflows/flows/{saved}/simulate"),
            &f.admin.cookie,
            &json!({"amount": 500}),
        )
        .await;
    assert_eq!(
        small.body["simulation"]["steps"].as_array().unwrap().len(),
        1
    );
    // Not saved: nothing is written, and what is wrong is said.
    let unsaved = w
        .post(
            "/v1/workflows/flows/simulate",
            &f.admin.cookie,
            &json!({"flow": {"name": ""}}),
        )
        .await;
    assert_eq!(
        unsaved.body["simulation"]["problems"][0],
        "Give the flow a name."
    );
    let alone = w.post("/v1/workflows/flows/simulate", &f.admin.cookie, &json!({"flow": {"name": "Solo", "steps": [{"name": "Me", "roles": [], "memberIds": [f.admin.member], "appliesFromAmount": 0}]}, "requesterId": f.admin.member})).await;
    assert!(
        alone.body["simulation"]["problems"][0]
            .as_str()
            .unwrap()
            .contains("No one other than the person asking")
    );
    assert_eq!(count(f, "select count(*) from workflow_flow").await, 1);
    assert_eq!(count(f, "select count(*) from workflow_case").await, 0);
    let bad = w
        .post(
            "/v1/workflows/flows/simulate",
            &f.admin.cookie,
            &json!({"amount": 1.5}),
        )
        .await;
    assert_eq!(
        (bad.status, said(&bad)),
        (
            StatusCode::BAD_REQUEST,
            "Enter the amount as a whole number."
        )
    );
}

async fn starting_a_request(f: &Fx) {
    let w = &f.world;
    let made = w
        .post("/v1/workflows/flows", &f.admin.cookie, &trip())
        .await;
    let id = made.body["flow"]["id"].as_str().unwrap().to_owned();
    let paused = w
        .post(
            "/v1/approvals",
            &f.desk.cookie,
            &json!({"flowId": id, "title": "Trip", "amount": 5}),
        )
        .await;
    assert_eq!(
        (paused.status, said(&paused)),
        (
            StatusCode::CONFLICT,
            "That flow is paused. Ask an administrator to switch it on."
        )
    );
    w.post(
        &format!("/v1/workflows/flows/{id}/activate"),
        &f.admin.cookie,
        &json!({}),
    )
    .await;
    let listed = w.get("/v1/approvals/flows", &f.desk.cookie).await;
    assert_eq!(
        listed.body["flows"][0]["stepNames"],
        json!(["Head of department", "Principal"])
    );
    for (body, why) in [
        (json!({"flowId": id, "title": "Trip"}), "Enter the amount."),
        (
            json!({"flowId": id, "title": "  ", "amount": 5}),
            "Say what you are asking approval for.",
        ),
        (
            json!({"flowId": id, "title": "x", "amount": 0}),
            "Enter the amount.",
        ),
    ] {
        let reply = w.post("/v1/approvals", &f.desk.cookie, &body).await;
        assert_eq!((reply.status, said(&reply)), (StatusCode::BAD_REQUEST, why));
    }
    let nobody = w
        .post(
            "/v1/approvals",
            &f.desk.cookie,
            &json!({"flowId": "3f2c1a9e-0000-4000-8000-000000000001", "title": "x", "amount": 5}),
        )
        .await;
    assert_eq!(nobody.status, StatusCode::NOT_FOUND);
    let small = ask(f, &id, 500).await;
    let big = ask(f, &id, 20000).await;
    let one = w
        .get(&format!("/v1/approvals/{small}"), &f.desk.cookie)
        .await
        .body["case"]
        .clone();
    let two = w
        .get(&format!("/v1/approvals/{big}"), &f.desk.cookie)
        .await
        .body["case"]
        .clone();
    assert_eq!(
        (one["stepCount"].clone(), two["stepCount"].clone()),
        (json!(1), json!(2))
    );
    assert_eq!(
        (
            one["stepName"].clone(),
            one["state"].clone(),
            one["can"]["decide"].clone(),
            one["can"]["cancel"].clone()
        ),
        (
            json!("Head of department"),
            json!("pending"),
            json!(false),
            json!(true)
        )
    );
    assert_eq!(one["events"][0]["kind"], "started");
    // The approvers of the first step are told, and not the person who asked.
    let told: Vec<Value> = sqlx::query_scalar(
        "select payload from outbox_event where topic = 'approval.waiting' order by created_at",
    )
    .fetch_all(&w.owner)
    .await
    .unwrap();
    let recipients: Vec<&str> = told[0]["recipients"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r.as_str().unwrap())
        .collect();
    assert!(
        recipients.contains(&f.teacher.member.as_str())
            && recipients.contains(&f.other_teacher.member.as_str())
    );
    assert!(!recipients.contains(&f.desk.member.as_str()));
    // The route is kept when the flow changes after.
    let mut moved = trip();
    moved["steps"] = json!([{"name": "Bursar", "roles": ["accountant"], "memberIds": [], "appliesFromAmount": 0}]);
    put(
        w,
        &format!("/v1/workflows/flows/{id}"),
        &f.admin.cookie,
        &moved,
    )
    .await;
    let kept = w
        .get(&format!("/v1/approvals/{big}"), &f.desk.cookie)
        .await
        .body["case"]
        .clone();
    assert_eq!(kept["route"]["steps"].as_array().unwrap().len(), 2);
    assert_eq!(kept["route"]["steps"][0]["name"], "Head of department");
    // Another institution does not see it.
    assert_eq!(
        w.get(&format!("/v1/approvals/{big}"), &f.owner_b.cookie)
            .await
            .status,
        StatusCode::NOT_FOUND
    );
    // No one else could approve: refused.
    let mut alone = trip();
    alone["name"] = json!("Alone");
    alone["steps"] =
        json!([{"name": "Me", "roles": [], "memberIds": [f.desk.member], "appliesFromAmount": 0}]);
    alone["escalateAfterHours"] = Value::Null;
    alone["escalateRole"] = Value::Null;
    alone["askAmount"] = json!(false);
    let alone = w
        .post("/v1/workflows/flows", &f.admin.cookie, &alone)
        .await
        .body["flow"]["id"]
        .as_str()
        .unwrap()
        .to_owned();
    sqlx::query("update workflow_flow set active = true where id = $1")
        .bind(&alone)
        .execute(&w.owner)
        .await
        .unwrap();
    let reply = w
        .post(
            "/v1/approvals",
            &f.desk.cookie,
            &json!({"flowId": alone, "title": "Me"}),
        )
        .await;
    assert_eq!(reply.status, StatusCode::CONFLICT);
    assert!(said(&reply).starts_with("No one other than the person asking can approve step 1"));
}

async fn deciding(f: &Fx) {
    let w = &f.world;
    let id = live_trip(f).await;
    let case = ask(f, &id, 20000).await;
    let approve = json!({"decision": "approve"});
    // The person who asked never decides; a stranger to the request learns nothing of it.
    let reply = decide(f, &f.desk, &case, &approve).await;
    assert_eq!(
        (reply.status, said(&reply)),
        (
            StatusCode::FORBIDDEN,
            "You asked for this, so someone else decides it."
        )
    );
    let reply = decide(f, &f.guardian, &case, &approve).await;
    assert_eq!(reply.status, StatusCode::FORBIDDEN);
    let reply = decide(f, &f.admin, &case, &approve).await;
    assert_eq!(
        (reply.status, said(&reply)),
        (
            StatusCode::FORBIDDEN,
            "You are not one of the approvers for this step."
        )
    );
    let accountant = person(w, A, "acct", "accountant").await;
    assert_eq!(
        decide(f, &accountant, &case, &approve).await.status,
        StatusCode::NOT_FOUND
    );
    // Step one, then step two, in order; each recorded.
    let first = decide(
        f,
        &f.teacher,
        &case,
        &json!({"decision": "approve", "step": 1, "note": "Fine"}),
    )
    .await;
    assert_eq!(first.status, StatusCode::OK, "{}", first.body);
    assert_eq!(
        (
            first.body["case"]["step"].clone(),
            first.body["case"]["stepName"].clone()
        ),
        (json!(2), json!("Principal"))
    );
    // Never someone who approved an earlier step.
    let reply = decide(
        f,
        &f.teacher,
        &case,
        &json!({"decision": "reject", "note": "no", "step": 2}),
    )
    .await;
    assert_eq!(reply.status, StatusCode::FORBIDDEN, "{}", reply.body);
    // Saying the same thing again changes nothing; the other way is refused.
    let again = decide(
        f,
        &f.teacher,
        &case,
        &json!({"decision": "approve", "step": 1}),
    )
    .await;
    assert_eq!(again.status, StatusCode::OK);
    let other_way = decide(
        f,
        &f.teacher,
        &case,
        &json!({"decision": "reject", "step": 1, "note": "changed my mind"}),
    )
    .await;
    assert_eq!(
        (other_way.status, said(&other_way)),
        (
            StatusCode::CONFLICT,
            "You already decided this step, the other way."
        )
    );
    let stale = decide(
        f,
        &f.other_teacher,
        &case,
        &json!({"decision": "approve", "step": 1}),
    )
    .await;
    assert_eq!(
        (stale.status, said(&stale)),
        (
            StatusCode::CONFLICT,
            "That step was already decided. Reload to see where it stands."
        )
    );
    let second = decide(
        f,
        &f.admin,
        &case,
        &json!({"decision": "approve", "step": 2}),
    )
    .await;
    assert_eq!(
        (second.status, second.body["case"]["state"].clone()),
        (StatusCode::OK, json!("approved"))
    );
    assert_eq!(
        count(
            f,
            &format!(
                "select count(*) from workflow_event where case_id = '{case}' and kind = 'approved'"
            )
        )
        .await,
        2
    );
    assert_eq!(
        count(
            f,
            "select count(*) from outbox_event where topic = 'approval.approved'"
        )
        .await,
        1
    );
    let done = decide(f, &f.other_admin, &case, &approve).await;
    assert_eq!(
        (done.status, said(&done)),
        (StatusCode::CONFLICT, "It was already decided.")
    );
    let history: Vec<String> = second.body["case"]["events"]
        .as_array()
        .unwrap()
        .iter()
        .map(|e| e["kind"].as_str().unwrap().to_owned())
        .collect();
    assert_eq!(history, ["started", "approved", "approved"]);
}

async fn rejecting_and_stale_screens(f: &Fx) {
    let id = live_trip(f).await;
    let case = ask(f, &id, 500).await;
    let no_reason = decide(f, &f.teacher, &case, &json!({"decision": "reject"})).await;
    assert_eq!(
        (no_reason.status, said(&no_reason)),
        (StatusCode::BAD_REQUEST, "Say why it is rejected.")
    );
    let rejected = decide(
        f,
        &f.teacher,
        &case,
        &json!({"decision": "reject", "note": "Too dear"}),
    )
    .await;
    assert_eq!(
        (rejected.status, rejected.body["case"]["state"].clone()),
        (StatusCode::OK, json!("rejected"))
    );
    assert_eq!(rejected.body["case"]["events"][1]["note"], "Too dear");
    assert_eq!(
        count(
            f,
            "select count(*) from outbox_event where topic = 'approval.rejected'"
        )
        .await,
        1
    );
    let after = decide(f, &f.other_teacher, &case, &json!({"decision": "approve"})).await;
    assert_eq!(after.status, StatusCode::CONFLICT);
    let bad = decide(f, &f.teacher, &case, &json!({"decision": "maybe"})).await;
    assert_eq!(
        (bad.status, said(&bad)),
        (StatusCode::BAD_REQUEST, "Approve or reject.")
    );
    // A decision for a step that has moved on.
    let big = ask(f, &id, 20000).await;
    decide(f, &f.teacher, &big, &json!({"decision": "approve"})).await;
    let stale = decide(
        f,
        &f.other_teacher,
        &big,
        &json!({"decision": "approve", "step": 1}),
    )
    .await;
    assert_eq!(
        (stale.status, said(&stale)),
        (
            StatusCode::CONFLICT,
            "That step was already decided. Reload to see where it stands."
        )
    );
}

async fn two_deciding_at_once(f: &Fx) {
    let id = live_trip(f).await;
    let case = ask(f, &id, 500).await;
    sqlx::raw_sql(
        "create function slow_event() returns trigger language plpgsql as $$ begin perform pg_sleep(0.3); return new; end $$;
         create trigger slow_event before insert on workflow_event for each row when (new.kind = 'approved') execute function slow_event();",
    )
    .execute(&f.world.owner)
    .await
    .unwrap();
    let who = [&f.teacher, &f.other_teacher];
    let approve = json!({"decision": "approve"});
    let replies = support::join_all(2, |n| decide(f, who[n], &case, &approve)).await;
    let ok = replies
        .iter()
        .filter(|r| r.status == StatusCode::OK)
        .count();
    assert_eq!(
        ok,
        2 - replies
            .iter()
            .filter(|r| r.status != StatusCode::OK)
            .count()
    );
    assert_eq!(
        count(
            f,
            &format!(
                "select count(*) from workflow_event where case_id = '{case}' and kind = 'approved'"
            )
        )
        .await,
        1,
        "one decision for the step"
    );
    let one = decide(f, &f.teacher, &case, &json!({"decision": "approve"})).await;
    let _ = one;
    // One person sending it twice at once decides once.
    let id2 = ask(f, &id, 600).await;
    let twice = json!({"decision": "approve", "step": 1});
    let replies = support::join_all(2, |_| decide(f, &f.teacher, &id2, &twice)).await;
    assert!(
        replies
            .iter()
            .all(|r| r.status == StatusCode::OK || r.status == StatusCode::CONFLICT),
        "{:?}",
        replies.iter().map(|r| r.status).collect::<Vec<_>>()
    );
    assert_eq!(
        count(
            f,
            &format!(
                "select count(*) from workflow_event where case_id = '{id2}' and kind = 'approved'"
            )
        )
        .await,
        1
    );
}

async fn withdrawing(f: &Fx) {
    let w = &f.world;
    let id = live_trip(f).await;
    let case = ask(f, &id, 500).await;
    let stranger = w
        .post(
            &format!("/v1/approvals/{case}/cancel"),
            &f.other_teacher.cookie,
            &json!({}),
        )
        .await;
    assert_eq!(stranger.status, StatusCode::NOT_FOUND);
    let done = w
        .post(
            &format!("/v1/approvals/{case}/cancel"),
            &f.desk.cookie,
            &json!({"note": "Changed plan"}),
        )
        .await;
    assert_eq!(
        (done.status, done.body["case"]["state"].clone()),
        (StatusCode::OK, json!("cancelled"))
    );
    let again = w
        .post(
            &format!("/v1/approvals/{case}/cancel"),
            &f.desk.cookie,
            &json!({}),
        )
        .await;
    assert_eq!(
        (again.status, said(&again)),
        (StatusCode::CONFLICT, "It was already decided.")
    );
    let second = ask(f, &id, 700).await;
    let by_admin = w
        .post(
            &format!("/v1/approvals/{second}/cancel"),
            &f.admin.cookie,
            &json!({}),
        )
        .await;
    assert_eq!(by_admin.status, StatusCode::OK);
}

async fn escalation(f: &Fx) {
    let w = &f.world;
    let id = live_trip(f).await;
    let case = ask(f, &id, 500).await;
    let long_ago = |hours: i32| {
        sqlx::query("update workflow_case set step_started_at = (now() at time zone 'utc') - make_interval(hours => $2) where id = $1")
            .bind(case.clone())
            .bind(hours)
            .execute(&w.owner)
    };
    // Not yet due: nothing happens however often it is looked at.
    w.get("/v1/approvals", &f.teacher.cookie).await;
    assert_eq!(
        count(
            f,
            "select count(*) from workflow_event where kind = 'escalated'"
        )
        .await,
        0
    );
    long_ago(25).await.unwrap();
    for _ in 0..3 {
        assert_eq!(
            w.get("/v1/approvals", &f.teacher.cookie).await.status,
            StatusCode::OK
        );
    }
    assert_eq!(
        count(
            f,
            "select count(*) from workflow_event where kind = 'escalated'"
        )
        .await,
        1,
        "the same however many times it is run"
    );
    assert_eq!(count(f, "select escalations from workflow_case").await, 1);
    let told: Value =
        sqlx::query_scalar("select payload from outbox_event where topic = 'approval.escalated'")
            .fetch_one(&w.owner)
            .await
            .unwrap();
    assert_eq!(told["recipients"], json!([f.owner.member]));
    // The owner can now decide it though the step does not name the owner.
    let seen = w
        .get(&format!("/v1/approvals/{case}"), &f.owner.cookie)
        .await;
    assert_eq!(seen.body["case"]["can"]["decide"], true, "{}", seen.body);
    // Twice, then left for an administrator, once.
    long_ago(25).await.unwrap();
    w.get("/v1/approvals", &f.teacher.cookie).await;
    long_ago(25).await.unwrap();
    for _ in 0..2 {
        w.get("/v1/approvals", &f.teacher.cookie).await;
    }
    assert_eq!(
        count(
            f,
            "select count(*) from workflow_event where kind = 'escalated'"
        )
        .await,
        2
    );
    assert_eq!(
        count(
            f,
            "select count(*) from workflow_event where kind = 'stalled'"
        )
        .await,
        1
    );
    let stalled = w
        .get("/v1/workflows/cases?stalled=1", &f.admin.cookie)
        .await;
    assert_eq!(
        (
            stalled.body["total"].clone(),
            stalled.body["counts"]["stalled"].clone()
        ),
        (json!(1), json!(1))
    );
    // Stepping in: start the stalled step over, or hand it to one more person.
    let retried = w
        .post(
            &format!("/v1/workflows/cases/{case}/retry"),
            &f.admin.cookie,
            &json!({"note": "again"}),
        )
        .await;
    assert_eq!(
        (retried.status, retried.body["case"]["stalled"].clone()),
        (StatusCode::OK, json!(false)),
        "{}",
        retried.body
    );
    let not_stalled = w
        .post(
            &format!("/v1/workflows/cases/{case}/retry"),
            &f.admin.cookie,
            &json!({}),
        )
        .await;
    assert_eq!(
        (not_stalled.status, said(&not_stalled)),
        (StatusCode::CONFLICT, "It is not stalled.")
    );
    let to_accountant = person(w, A, "acct2", "accountant").await;
    let handed = w
        .post(
            &format!("/v1/workflows/cases/{case}/reassign"),
            &f.admin.cookie,
            &json!({"memberId": to_accountant.member, "note": "Please"}),
        )
        .await;
    assert_eq!(handed.status, StatusCode::OK, "{}", handed.body);
    let last = handed.body["case"]["events"]
        .as_array()
        .unwrap()
        .last()
        .unwrap()
        .clone();
    assert_eq!(
        (last["kind"].clone(), last["note"].clone()),
        (json!("reassigned"), json!("Handed to Person acct2. Please"))
    );
    assert_eq!(
        decide(f, &to_accountant, &case, &json!({"decision": "approve"}))
            .await
            .status,
        StatusCode::OK
    );
    // Not to the person who asked, nor to someone already able, nor to a stranger.
    let case2 = ask(f, &id, 800).await;
    for (member, why) in [
        (
            f.desk.member.as_str(),
            "The person who asked cannot approve their own request.",
        ),
        (
            f.teacher.member.as_str(),
            "Person teacher can already approve this step.",
        ),
    ] {
        let reply = w
            .post(
                &format!("/v1/workflows/cases/{case2}/reassign"),
                &f.admin.cookie,
                &json!({"memberId": member}),
            )
            .await;
        assert_eq!((reply.status, said(&reply)), (StatusCode::CONFLICT, why));
    }
    let reply = w
        .post(
            &format!("/v1/workflows/cases/{case2}/reassign"),
            &f.admin.cookie,
            &json!({"memberId": f.owner_b.member}),
        )
        .await;
    assert_eq!(
        (reply.status, said(&reply)),
        (StatusCode::NOT_FOUND, "That person was not found.")
    );
}

async fn finding_requests(f: &Fx) {
    let w = &f.world;
    let id = live_trip(f).await;
    let mine = ask(f, &id, 500).await;
    let other = ask(f, &id, 20000).await;
    let waiting = w.get("/v1/approvals", &f.teacher.cookie).await;
    assert_eq!(waiting.body["cases"].as_array().unwrap().len(), 2);
    assert!(
        waiting.body["cases"]
            .as_array()
            .unwrap()
            .iter()
            .all(|c| c["can"]["decide"] == true)
    );
    assert_eq!(
        w.get("/v1/approvals", &f.desk.cookie).await.body["cases"]
            .as_array()
            .unwrap()
            .len(),
        0,
        "the asker decides nothing"
    );
    let asked = w.get("/v1/approvals?scope=mine", &f.desk.cookie).await;
    assert_eq!(asked.body["cases"].as_array().unwrap().len(), 2);
    assert_eq!(
        w.get("/v1/approvals?scope=all", &f.desk.cookie)
            .await
            .status,
        StatusCode::BAD_REQUEST
    );
    // Those who run the institution see all of it, narrowed by state and a word.
    decide(
        f,
        &f.teacher,
        &mine,
        &json!({"decision": "reject", "note": "no thanks"}),
    )
    .await;
    let all = w.get("/v1/workflows/cases", &f.admin.cookie).await;
    assert_eq!(
        (
            all.body["total"].clone(),
            all.body["counts"]["pending"].clone(),
            all.body["counts"]["rejected"].clone()
        ),
        (json!(2), json!(1), json!(1))
    );
    let narrowed = w
        .get("/v1/workflows/cases?state=rejected&q=trip", &f.admin.cookie)
        .await;
    assert_eq!(narrowed.body["cases"].as_array().unwrap().len(), 1);
    assert_eq!(
        w.get("/v1/workflows/cases?state=nope", &f.admin.cookie)
            .await
            .status,
        StatusCode::BAD_REQUEST
    );
    // A member who has nothing to do with a request does not find it.
    let accountant = person(w, A, "acct3", "accountant").await;
    assert_eq!(
        w.get(&format!("/v1/approvals/{other}"), &accountant.cookie)
            .await
            .status,
        StatusCode::NOT_FOUND
    );
    // Another institution sees none of it.
    assert_eq!(
        w.get("/v1/workflows/cases", &f.owner_b.cookie).await.body["total"],
        0
    );
    let b_view = f.world.without_rls();
    assert_eq!(
        b_view
            .get(&format!("/v1/approvals/{other}"), &f.owner_b.cookie)
            .await
            .status,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        count(
            f,
            &format!("select count(*) from workflow_case where workspace_id = '{B}'")
        )
        .await,
        0
    );
}

async fn a_failure_rolls_everything_back(f: &Fx) {
    let id = live_trip(f).await;
    sqlx::raw_sql(
        "create function refuse_outbox() returns trigger language plpgsql as $$ begin if new.topic = 'approval.waiting' then raise exception 'no mail today'; end if; return new; end $$;
         create trigger refuse_outbox before insert on outbox_event for each row execute function refuse_outbox();",
    )
    .execute(&f.world.owner)
    .await
    .unwrap();
    let reply = f
        .world
        .post(
            "/v1/approvals",
            &f.desk.cookie,
            &json!({"flowId": id, "title": "Trip", "amount": 5}),
        )
        .await;
    assert_eq!(reply.status, StatusCode::INTERNAL_SERVER_ERROR);
    assert!(!reply.body.to_string().contains("no mail today"));
    assert_eq!(
        count(f, "select count(*) from workflow_case").await,
        0,
        "no case without its announcement"
    );
    assert_eq!(count(f, "select count(*) from workflow_event").await, 0);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn workflows_end_to_end() {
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
    case!(who_may_do_what);
    case!(defining_a_flow);
    case!(trying_a_flow);
    case!(starting_a_request);
    case!(deciding);
    case!(rejecting_and_stale_screens);
    case!(two_deciding_at_once);
    case!(withdrawing);
    case!(escalation);
    case!(finding_requests);
    case!(a_failure_rolls_everything_back);
}
