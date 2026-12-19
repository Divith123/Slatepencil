//! Payroll end to end: the real router and SQL on a private PostgreSQL, as the unprivileged role.
//! Each case repeats a scenario of the legacy `payroll.e2e-spec.ts`, then the things the Rust port
//! adds: a retried step answers the same, two steps at once cannot both land, and a failure rolls
//! back the step with its history.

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
use support::{Reply, World, join_all};
use tower::ServiceExt;

const WS: &str = "w-payroll1";
const OTHER: &str = "w-payroll2";
const NILA: &str = "00000000-0000-4000-8000-0000000000a1";
const OMAR: &str = "00000000-0000-4000-8000-0000000000a2";
/// 22,000.00 in minor units: it divides by the 22 working days of January 2026.
const BASIC: i64 = 2_200_000;
const PER_DAY: i64 = 100_000;
fn january() -> Value {
    json!({"year": 2026, "month": 1})
}

async fn send(
    w: &World,
    method: &str,
    path: &str,
    cookie: &str,
    headers: &[(&str, &str)],
    body: Option<&Value>,
) -> Reply {
    let mut request = Request::builder()
        .method(method)
        .uri(path)
        .header("cookie", cookie);
    for (name, value) in headers {
        request = request.header(*name, *value);
    }
    let payload = body.map_or_else(Body::empty, |b| Body::from(serde_json::to_vec(b).unwrap()));
    if body.is_some() {
        request = request.header("content-type", "application/json");
    }
    let response = w
        .router
        .clone()
        .oneshot(request.body(payload).unwrap())
        .await
        .unwrap();
    let (parts, body) = response.into_parts();
    let bytes = body.collect().await.unwrap().to_bytes();
    Reply {
        status: parts.status,
        headers: parts.headers,
        body: serde_json::from_slice(&bytes).unwrap_or(Value::Null),
    }
}

struct Office {
    w: World,
    owner: String,
    b: String,
    c: String,
    d: String,
    teacher: String,
    guardian: String,
    stranger: String,
    b_member: String,
}

/// An office with an owner, three admins, a teacher and a parent, two people on the staff list and
/// a Monday-to-Friday week; and another institution beside it.
async fn office(server: &TempPostgres) -> Office {
    let w = World::new(server).await;
    for sql in [
        include_str!("../../../../crates/persistence/rls/parts/finance/payroll.sql"),
        include_str!("../../../../crates/persistence/rls/parts/people/staff.sql"),
    ] {
        sqlx::raw_sql(sql).execute(&w.owner).await.unwrap();
    }
    let (founder, owner) = w.person("owner").await;
    w.workspace(WS, &founder).await;
    w.member(WS, &founder, "owner").await;
    let (founder2, stranger) = w.person("stranger").await;
    w.workspace(OTHER, &founder2).await;
    w.member(OTHER, &founder2, "owner").await;
    let (b_member, b) = w.staff_member(WS, "b", "admin").await;
    let (_, c) = w.staff_member(WS, "c", "admin").await;
    let (_, d) = w.staff_member(WS, "d", "admin").await;
    let (_, teacher) = w.staff_member(WS, "teacher", "teacher").await;
    let (_, guardian) = w.staff_member(WS, "guardian", "guardian").await;
    sqlx::query("update workspace set working_week = '[\"mon\",\"tue\",\"wed\",\"thu\",\"fri\"]'::jsonb where id = $1")
        .bind(WS)
        .execute(&w.owner)
        .await
        .unwrap();
    for (id, first, last, email) in [
        (NILA, "Nila", "Menon", "u-b@example.test"),
        (OMAR, "Omar", "Khan", ""),
    ] {
        sqlx::query("insert into staff_member (id, workspace_id, first_name, last_name, email) values ($1, $2, $3, $4, $5)")
            .bind(id)
            .bind(WS)
            .bind(first)
            .bind(last)
            .bind(email)
            .execute(&w.owner)
            .await
            .unwrap();
    }
    Office {
        w,
        owner,
        b,
        c,
        d,
        teacher,
        guardian,
        stranger,
        b_member,
    }
}

fn salary(staff: &str, from: &str, basic: i64) -> Value {
    json!({"staffId": staff, "effectiveFrom": from, "basicAmount": basic, "components": [
        {"kind": "allowance", "label": "House rent", "amount": 200_000},
        {"kind": "deduction", "label": "Pension", "amount": 100_000},
    ]})
}

impl Office {
    async fn post(&self, who: &str, path: &str, body: &Value) -> Reply {
        send(&self.w, "POST", path, who, &[], Some(body)).await
    }

    async fn get(&self, who: &str, path: &str) -> Reply {
        send(&self.w, "GET", path, who, &[], None).await
    }

    async fn put(&self, who: &str, path: &str, body: &Value) -> Reply {
        send(&self.w, "PUT", path, who, &[], Some(body)).await
    }

    async fn keyed(&self, who: &str, path: &str, key: &str, body: Option<&Value>) -> Reply {
        send(
            &self.w,
            "POST",
            path,
            who,
            &[("idempotency-key", key)],
            body,
        )
        .await
    }

    /// Both people are paid the same from 2025.
    async fn salaries(&self) {
        for staff in [NILA, OMAR] {
            let made = self
                .post(
                    &self.owner,
                    "/v1/payroll/structures",
                    &salary(staff, "2025-01-01", BASIC),
                )
                .await;
            assert_eq!(made.status, StatusCode::CREATED, "{:?}", made.body);
        }
    }

    async fn leave_type(&self, name: &str, paid: bool, days: i64) -> String {
        let made = self
            .post(
                &self.owner,
                "/v1/payroll/leave/types",
                &json!({"name": name, "paid": paid, "daysPerYear": days}),
            )
            .await;
        assert_eq!(made.status, StatusCode::CREATED, "{:?}", made.body);
        made.body["types"]
            .as_array()
            .unwrap()
            .iter()
            .find(|t| t["name"] == name)
            .unwrap()["id"]
            .as_str()
            .unwrap()
            .to_owned()
    }

    async fn ask(&self, who: &str, staff: &str, kind: &str, from: &str, to: &str) -> Reply {
        self.post(
            who,
            "/v1/payroll/leave/requests",
            &json!({"staffId": staff, "typeId": kind, "from": from, "to": to}),
        )
        .await
    }

    async fn decide(&self, who: &str, request: &str, decision: &str) -> Reply {
        self.post(
            who,
            &format!("/v1/payroll/leave/requests/{request}/decision"),
            &json!({"decision": decision}),
        )
        .await
    }

    async fn run(&self, who: &str) -> String {
        let made = self.post(who, "/v1/payroll/runs", &january()).await;
        assert_eq!(made.status, StatusCode::CREATED, "{:?}", made.body);
        made.body["run"]["id"].as_str().unwrap().to_owned()
    }

    async fn step(&self, who: &str, run: &str, step: &str) -> Reply {
        self.post(who, &format!("/v1/payroll/runs/{run}/{step}"), &json!({}))
            .await
    }
}

fn request_id(reply: &Reply) -> String {
    reply.body["request"]["id"].as_str().unwrap().to_owned()
}

async fn who_reaches_the_office(o: &Office) {
    for path in [
        "/v1/payroll/structures",
        "/v1/payroll/runs",
        "/v1/payroll/claims",
        "/v1/payroll/leave/types",
        "/v1/payroll/shifts",
        "/v1/payroll/time",
    ] {
        assert_eq!(
            o.get(&o.teacher, path).await.status,
            StatusCode::FORBIDDEN,
            "{path}"
        );
        assert_eq!(o.get(&o.owner, path).await.status, StatusCode::OK, "{path}");
    }
    assert_eq!(
        o.post(&o.teacher, "/v1/payroll/runs", &january())
            .await
            .status,
        StatusCode::FORBIDDEN
    );
    let mine = o.get(&o.teacher, "/v1/payroll/my/summary").await;
    assert_eq!(mine.status, StatusCode::OK);
    assert!(
        mine.body["staff"].is_null(),
        "a teacher not on the staff list reads an empty page"
    );
    assert_eq!(
        o.get(&o.guardian, "/v1/payroll/my/summary").await.status,
        StatusCode::FORBIDDEN,
        "a parent is not staff"
    );
    let people = o.get(&o.owner, "/v1/payroll/structures").await;
    assert_eq!(people.body["staff"].as_array().unwrap().len(), 2);
    assert_eq!(people.body["currency"], "USD");
}

async fn salary_versions(o: &Office) {
    o.salaries().await;
    let later = o
        .post(
            &o.owner,
            "/v1/payroll/structures",
            &salary(NILA, "2099-01-01", BASIC + 500_000),
        )
        .await;
    assert_eq!(later.status, StatusCode::CREATED);
    let versions = o
        .get(&o.owner, &format!("/v1/payroll/structures/{NILA}"))
        .await;
    let dates: Vec<&str> = versions.body["versions"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v["effectiveFrom"].as_str().unwrap())
        .collect();
    assert_eq!(dates, ["2025-01-01", "2099-01-01"], "oldest first");
    assert_eq!(
        versions.body["versions"][0]["components"]
            .as_array()
            .unwrap()
            .len(),
        2
    );
    let now = o.get(&o.owner, "/v1/payroll/structures").await;
    let nila = now.body["staff"]
        .as_array()
        .unwrap()
        .iter()
        .find(|s| s["staffId"] == NILA)
        .unwrap();
    assert_eq!(
        nila["structure"]["basicAmount"], BASIC,
        "the version of 2099 does not pay yet"
    );
    assert_eq!(nila["versions"], 2);
    let twice = o
        .post(
            &o.owner,
            "/v1/payroll/structures",
            &salary(NILA, "2025-01-01", BASIC),
        )
        .await;
    assert_eq!(twice.status, StatusCode::CONFLICT);
    assert_eq!(
        twice.body["detail"],
        "A version of this pay already starts on 2025-01-01."
    );
    for (body, said) in [
        (
            salary(NILA, "2026-02-31", BASIC),
            "Use a date written as YYYY-MM-DD.",
        ),
        (
            salary(NILA, "2026-02-01", 5_000_000_000),
            "Give the amount as a whole number of minor units.",
        ),
        (
            salary("00000000-0000-4000-8000-0000000000ff", "2026-02-01", BASIC),
            "That person is not on the staff list.",
        ),
        (
            json!({"staffId": NILA, "effectiveFrom": "2026-02-01", "basicAmount": -1}),
            "The basic pay cannot be negative.",
        ),
    ] {
        let refused = o.post(&o.owner, "/v1/payroll/structures", &body).await;
        assert_eq!(refused.body["detail"], said);
    }
    assert_eq!(
        o.get(&o.owner, "/v1/payroll/structures/not-an-id")
            .await
            .status,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        o.get(&o.stranger, &format!("/v1/payroll/structures/{NILA}"))
            .await
            .status,
        StatusCode::NOT_FOUND,
        "another institution's person is not found"
    );
}

async fn leave(o: &Office) {
    let casual = o.leave_type("Casual", true, 12).await;
    let dup = o
        .post(
            &o.owner,
            "/v1/payroll/leave/types",
            &json!({"name": " Casual ", "paid": true, "daysPerYear": 3}),
        )
        .await;
    assert_eq!(dup.status, StatusCode::CONFLICT);
    assert_eq!(
        dup.body["detail"],
        "There is already a kind of leave called Casual."
    );
    let patched = send(
        &o.w,
        "PATCH",
        &format!("/v1/payroll/leave/types/{casual}"),
        &o.owner,
        &[],
        Some(&json!({"name": "Casual", "paid": true, "daysPerYear": 12})),
    )
    .await;
    assert_eq!(patched.status, StatusCode::OK);
    assert_eq!(
        send(
            &o.w,
            "PATCH",
            "/v1/payroll/leave/types/00000000-0000-4000-8000-0000000000ee",
            &o.owner,
            &[],
            Some(&json!({"name": "x", "paid": true, "daysPerYear": 1}))
        )
        .await
        .status,
        StatusCode::NOT_FOUND
    );

    // The owner asks for Omar: five working days from a Monday, the weekend never spends a balance.
    let asked = o
        .ask(&o.owner, OMAR, &casual, "2026-01-12", "2026-01-18")
        .await;
    assert_eq!(asked.status, StatusCode::CREATED, "{:?}", asked.body);
    assert_eq!(asked.body["request"]["days"], 5);
    let first = request_id(&asked);
    for (from, to, said) in [
        (
            "2026-01-10",
            "2026-01-11",
            "That stretch holds no working day, so there is no leave to ask.",
        ),
        (
            "2026-01-20",
            "2026-01-19",
            "The leave cannot end before it starts.",
        ),
        (
            "2026-02-30",
            "2026-03-01",
            "Use a date written as YYYY-MM-DD.",
        ),
    ] {
        assert_eq!(
            o.ask(&o.owner, OMAR, &casual, from, to).await.body["detail"],
            said
        );
    }
    assert_eq!(
        o.decide(&o.owner, &first, "approved").await.status,
        StatusCode::FORBIDDEN,
        "nobody decides their own ask"
    );
    assert_eq!(
        o.decide(&o.b, &first, "approved").await.status,
        StatusCode::OK
    );
    assert_eq!(
        o.decide(&o.c, &first, "rejected").await.status,
        StatusCode::CONFLICT,
        "decided once"
    );
    let balances = o
        .get(
            &o.owner,
            &format!("/v1/payroll/leave/balances?staffId={OMAR}&year=2026"),
        )
        .await;
    let casual_row = &balances.body["balances"][0];
    assert_eq!(
        (
            casual_row["granted"].as_i64(),
            casual_row["taken"].as_i64(),
            casual_row["left"].as_i64()
        ),
        (Some(12), Some(5), Some(7))
    );

    // A stretch an approved leave covers is refused; so is one the balance cannot carry.
    let clash = o
        .ask(&o.owner, OMAR, &casual, "2026-01-14", "2026-01-15")
        .await;
    assert_eq!(clash.status, StatusCode::CONFLICT);
    assert_eq!(
        clash.body["detail"],
        "An approved leave already covers 2026-01-12."
    );
    let grant = o
        .put(
            &o.owner,
            "/v1/payroll/leave/balances",
            &json!({"staffId": OMAR, "year": 2026, "grants": [{"typeId": casual, "days": 6}]}),
        )
        .await;
    assert_eq!(grant.status, StatusCode::OK, "{:?}", grant.body);
    assert_eq!(grant.body["balances"][0]["granted"], 6);
    let more = o
        .ask(&o.owner, OMAR, &casual, "2026-01-19", "2026-01-21")
        .await;
    let refused = o.decide(&o.c, &request_id(&more), "approved").await;
    assert_eq!(refused.status, StatusCode::CONFLICT);
    assert_eq!(
        refused.body["detail"],
        "That leave would take 8 days of the 6 granted this year."
    );
    let bad = o
        .put(
            &o.owner,
            "/v1/payroll/leave/balances",
            &json!({"staffId": OMAR, "year": 2026, "grants": [{"typeId": "nope", "days": 6}]}),
        )
        .await;
    assert_eq!(
        bad.body["detail"],
        "One of those kinds of leave is not on file."
    );

    // Taking an ask back: only while pending; the list shows the newest first and filters.
    let cancelled = o
        .post(
            &o.owner,
            &format!("/v1/payroll/leave/requests/{}/cancel", request_id(&more)),
            &json!({}),
        )
        .await;
    assert_eq!(cancelled.body["request"]["status"], "cancelled");
    assert_eq!(
        cancelled.body["request"]["decisionNote"],
        "Taken back before a decision."
    );
    let again = o
        .post(
            &o.owner,
            &format!("/v1/payroll/leave/requests/{first}/cancel"),
            &json!({}),
        )
        .await;
    assert_eq!(again.status, StatusCode::CONFLICT);
    let listed = o
        .get(
            &o.owner,
            "/v1/payroll/leave/requests?status=approved&year=2026",
        )
        .await;
    assert_eq!(listed.body["total"], 1);
    assert_eq!(listed.body["requests"][0]["staffName"], "Omar Khan");
    assert_eq!(
        o.get(&o.owner, "/v1/payroll/leave/requests?status=bogus")
            .await
            .body["detail"],
        "Pick a status to filter by."
    );
    assert_eq!(
        o.w.count("select count(*) from record_activity where kind = 'leave.decided'")
            .await,
        1
    );

    // Another institution sees none of it.
    assert_eq!(
        o.decide(&o.stranger, &first, "approved").await.status,
        StatusCode::NOT_FOUND
    );
}

async fn two_overlapping_approvals_at_once(o: &Office) {
    let casual = o.leave_type("Casual", true, 0).await;
    let one = request_id(
        &o.ask(&o.owner, OMAR, &casual, "2026-03-02", "2026-03-04")
            .await,
    );
    let two = request_id(
        &o.ask(&o.owner, OMAR, &casual, "2026-03-03", "2026-03-05")
            .await,
    );
    sqlx::raw_sql(
        "create function slow_leave() returns trigger language plpgsql as $$ begin
           if new.status = 'approved' then perform pg_sleep(0.4); end if; return new; end $$;
         create trigger slow_leave before update on leave_request for each row execute function slow_leave();",
    )
    .execute(&o.w.owner)
    .await
    .unwrap();
    let ids = [one, two];
    let who = [&o.b, &o.c];
    let replies = join_all(2, |i| o.decide(who[i], &ids[i], "approved")).await;
    let mut statuses: Vec<u16> = replies.iter().map(|r| r.status.as_u16()).collect();
    statuses.sort_unstable();
    assert_eq!(
        statuses,
        [200, 409],
        "one wins, the other finds the days taken"
    );
    assert_eq!(
        o.w.count("select count(*) from leave_request where status = 'approved'")
            .await,
        1
    );
}

async fn staff_time(o: &Office) {
    let casual = o.leave_type("Casual", true, 12).await;
    let marked = o
        .put(&o.owner, "/v1/payroll/time", &json!({"date": "2026-01-05", "marks": [
            {"staffId": NILA, "state": "present"}, {"staffId": OMAR, "state": "absent", "note": "  flu  "}]}))
        .await;
    assert_eq!(marked.status, StatusCode::OK, "{:?}", marked.body);
    let omar = marked.body["marks"]
        .as_array()
        .unwrap()
        .iter()
        .find(|m| m["staffId"] == OMAR)
        .unwrap()
        .clone();
    assert_eq!(
        (
            omar["state"].as_str(),
            omar["note"].as_str(),
            omar["markedByName"].as_str()
        ),
        (Some("absent"), Some("flu"), Some("Person owner"))
    );
    for (body, said) in [
        (
            json!({"date": "2999-01-05", "marks": []}),
            "Staff time cannot be marked for a future date.",
        ),
        (
            json!({"date": "2026-01-05", "marks": [{"staffId": NILA, "state": "present"}, {"staffId": NILA, "state": "absent"}]}),
            "One person cannot carry two marks for the same day.",
        ),
        (
            json!({"date": "2026-01-05", "marks": [{"staffId": "nobody", "state": "present"}]}),
            "One of those people is not on the staff list.",
        ),
        (
            json!({"date": "2026-01-05", "marks": [{"staffId": NILA, "state": "paid"}]}),
            "Mark the day present or absent.",
        ),
    ] {
        assert_eq!(
            o.put(&o.owner, "/v1/payroll/time", &body).await.body["detail"],
            said
        );
    }
    let asked = o
        .ask(&o.owner, OMAR, &casual, "2026-01-07", "2026-01-07")
        .await;
    assert_eq!(
        o.decide(&o.b, &request_id(&asked), "approved").await.status,
        StatusCode::OK
    );
    let covered = o
        .put(
            &o.owner,
            "/v1/payroll/time",
            &json!({"date": "2026-01-07", "marks": [{"staffId": OMAR, "state": "present"}]}),
        )
        .await;
    assert_eq!(covered.status, StatusCode::CONFLICT);
    let day = o.get(&o.owner, "/v1/payroll/time?date=2026-01-07").await;
    let on_leave: Vec<bool> = day.body["marks"]
        .as_array()
        .unwrap()
        .iter()
        .map(|m| m["onLeave"].as_bool().unwrap())
        .collect();
    assert_eq!(on_leave, [false, true], "Nila then Omar by name");
    assert_eq!(
        o.get(&o.owner, "/v1/payroll/time?date=2026-02-31")
            .await
            .body["detail"],
        "Use a date written as YYYY-MM-DD."
    );

    let week = o
        .put(&o.owner, "/v1/payroll/shifts", &json!({"staffId": NILA, "days": [
            {"weekday": 1, "start": "08:00", "end": "16:00"}, {"weekday": 2, "start": "08:00", "end": "16:00"}]}))
        .await;
    assert_eq!(week.status, StatusCode::OK);
    let monday = o.get(&o.owner, "/v1/payroll/time?date=2026-01-05").await;
    assert_eq!(
        monday.body["marks"][0]["shift"],
        json!({"start": "08:00", "end": "16:00"})
    );
    for (days, said) in [
        (
            json!([{"weekday": 1, "start": "08:00", "end": "16:00"}, {"weekday": 1, "start": "09:00", "end": "10:00"}]),
            "One day of the week cannot appear twice.",
        ),
        (
            json!([{"weekday": 1, "start": "16:00", "end": "08:00"}]),
            "The day cannot end before it starts.",
        ),
        (
            json!([{"weekday": 1, "start": "8:00", "end": "16:00"}]),
            "Use a time written as HH:MM.",
        ),
    ] {
        assert_eq!(
            o.put(
                &o.owner,
                "/v1/payroll/shifts",
                &json!({"staffId": NILA, "days": days})
            )
            .await
            .body["detail"],
            said
        );
    }
    assert_eq!(
        o.get(&o.owner, "/v1/payroll/shifts").await.body["shifts"][0]["days"]
            .as_array()
            .unwrap()
            .len(),
        2,
        "a refused week changes nothing"
    );
    let replaced = o
        .put(
            &o.owner,
            "/v1/payroll/shifts",
            &json!({"staffId": NILA, "days": []}),
        )
        .await;
    assert_eq!(
        replaced.body["shifts"][0]["days"].as_array().unwrap().len(),
        0
    );
    assert_eq!(
        o.put(
            &o.owner,
            "/v1/payroll/shifts",
            &json!({"staffId": "nobody", "days": []})
        )
        .await
        .status,
        StatusCode::NOT_FOUND
    );
}

async fn the_pay_run(o: &Office) {
    o.salaries().await;
    let unpaid = o.leave_type("Unpaid leave", false, 0).await;
    let asked = o
        .ask(&o.owner, OMAR, &unpaid, "2026-01-12", "2026-01-14")
        .await;
    assert_eq!(
        o.decide(&o.b, &request_id(&asked), "approved").await.status,
        StatusCode::OK
    );
    let claim = o
        .post(&o.owner, "/v1/payroll/claims", &json!({"staffId": OMAR, "date": "2026-01-05", "label": "Lab supplies", "amount": 50_000}))
        .await;
    assert_eq!(claim.status, StatusCode::CREATED);
    let claim_id = claim.body["claims"][0]["id"].as_str().unwrap().to_owned();
    assert_eq!(
        o.post(
            &o.owner,
            &format!("/v1/payroll/claims/{claim_id}/decision"),
            &json!({"decision": "approved"})
        )
        .await
        .body["detail"],
        "Nobody decides their own claim. Ask someone else to review it."
    );
    assert_eq!(
        o.post(
            &o.b,
            &format!("/v1/payroll/claims/{claim_id}/decision"),
            &json!({"decision": "approved"})
        )
        .await
        .status,
        StatusCode::OK
    );

    let prepared = o.post(&o.owner, "/v1/payroll/runs", &january()).await;
    assert_eq!(prepared.status, StatusCode::CREATED);
    let run = prepared.body["run"]["id"].as_str().unwrap().to_owned();
    assert_eq!(
        (
            prepared.body["run"]["status"].as_str(),
            prepared.body["run"]["people"].as_i64()
        ),
        (Some("draft"), Some(2))
    );
    let slips = prepared.body["payslips"].as_array().unwrap().clone();
    let omar = slips.iter().find(|s| s["staffId"] == OMAR).unwrap();
    assert_eq!(omar["gross"], BASIC + 200_000 + 50_000);
    assert_eq!(omar["deductions"], 100_000 + 3 * PER_DAY);
    assert_eq!(
        omar["net"].as_i64().unwrap(),
        omar["gross"].as_i64().unwrap() - omar["deductions"].as_i64().unwrap()
    );
    let labels: Vec<&str> = omar["lines"]
        .as_array()
        .unwrap()
        .iter()
        .map(|l| l["label"].as_str().unwrap())
        .collect();
    assert!(
        labels.contains(&"Unpaid leave (3 days)")
            && labels.contains(&"Reimbursement: Lab supplies"),
        "{labels:?}"
    );
    let nila = slips.iter().find(|s| s["staffId"] == NILA).unwrap().clone();
    assert_eq!(
        (nila["gross"].as_i64(), nila["deductions"].as_i64()),
        (Some(BASIC + 200_000), Some(100_000))
    );

    // A hand-added line on one's own payslip stops that person signing the run.
    let line = o
        .post(&o.b, &format!("/v1/payroll/runs/{run}/lines"), &json!({"slipId": nila["id"], "kind": "deduction", "label": " Salary  advance ", "amount": 25_000}))
        .await;
    assert_eq!(line.status, StatusCode::OK, "{:?}", line.body);
    let after = line.body["payslips"]
        .as_array()
        .unwrap()
        .iter()
        .find(|s| s["staffId"] == NILA)
        .unwrap()
        .clone();
    assert_eq!(
        after["net"].as_i64().unwrap(),
        nila["gross"].as_i64().unwrap() - 125_000
    );
    assert!(
        after["lines"]
            .as_array()
            .unwrap()
            .iter()
            .any(|l| l["label"] == "Salary advance" && l["addedByName"] == "Person b")
    );
    assert_eq!(
        o.step(&o.b, &run, "review").await.status,
        StatusCode::FORBIDDEN
    );
    assert_eq!(
        o.step(&o.owner, &run, "review").await.body["detail"],
        "Nobody reviews a run they prepared. Ask someone else."
    );
    assert_eq!(
        o.step(&o.c, &run, "approve").await.status,
        StatusCode::CONFLICT,
        "not reviewed yet"
    );
    assert_eq!(
        o.step(&o.c, &run, "review").await.body["run"]["status"],
        "reviewed"
    );
    for who in [&o.owner, &o.c, &o.b] {
        assert_eq!(
            o.step(who, &run, "approve").await.status,
            StatusCode::FORBIDDEN
        );
    }
    assert_eq!(
        o.step(&o.d, &run, "approve").await.body["run"]["status"],
        "approved"
    );
    let posted = o.step(&o.d, &run, "post").await;
    assert_eq!(posted.status, StatusCode::OK);
    let total = &posted.body["run"];
    assert_eq!(total["status"], "posted");
    assert_eq!(total["gross"], BASIC * 2 + 200_000 * 2 + 50_000);
    assert_eq!(total["deductions"], 100_000 * 2 + 3 * PER_DAY + 25_000);
    assert_eq!(
        (
            total["preparedByName"].as_str(),
            total["reviewedByName"].as_str(),
            total["approvedByName"].as_str(),
            total["postedByName"].as_str()
        ),
        (
            Some("Person owner"),
            Some("Person c"),
            Some("Person d"),
            Some("Person d")
        )
    );

    // The claim went out with it; the history names every step; the run is frozen.
    let paid = o.get(&o.owner, "/v1/payroll/claims?status=paid").await;
    assert_eq!(paid.body["claims"].as_array().unwrap().len(), 1);
    assert_eq!(
        o.w.count(&format!(
            "select count(*) from reimbursement where paid_through_run_id = '{run}'"
        ))
        .await,
        1
    );
    let kinds: i64 = o.w.count(&format!("select count(distinct kind) from record_activity where target_type = 'pay_run' and target_id = '{run}'")).await;
    assert_eq!(
        kinds, 4,
        "prepared, reviewed, approved and posted each leave an entry"
    );
    assert_eq!(o.w.count(&format!("select count(*) from pay_run where id = '{run}' and prepared_at <= reviewed_at and reviewed_at <= approved_at and approved_at <= posted_at")).await, 1);
    assert_eq!(
        o.post(&o.owner, "/v1/payroll/runs", &january()).await.body["detail"],
        "The pay run for 2026-01 already exists."
    );
    let late = o
        .post(
            &o.owner,
            &format!("/v1/payroll/runs/{run}/lines"),
            &json!({"slipId": nila["id"], "kind": "earning", "label": "Bonus", "amount": 1}),
        )
        .await;
    assert_eq!(
        late.body["detail"],
        "Only a draft run can still be changed."
    );
    let gone = send(
        &o.w,
        "DELETE",
        &format!("/v1/payroll/runs/{run}"),
        &o.owner,
        &[],
        None,
    )
    .await;
    assert_eq!(gone.body["detail"], "Only a draft run can be deleted.");
    assert_eq!(
        o.step(&o.d, &run, "post").await.status,
        StatusCode::CONFLICT,
        "posted once"
    );

    // The list: numbers, newest period first, `total` as the legacy counted it (payslips in all runs).
    let february = o
        .post(
            &o.owner,
            "/v1/payroll/runs",
            &json!({"year": 2026, "month": 2}),
        )
        .await;
    assert_eq!(february.status, StatusCode::CREATED);
    let runs = o.get(&o.owner, "/v1/payroll/runs").await;
    assert_eq!(runs.body["runs"][0]["month"], 2);
    assert!(runs.body["runs"][1]["gross"].is_i64() && runs.body["runs"][1]["people"].is_i64());
    assert_eq!(runs.body["total"], 4);
    assert_eq!(
        o.get(&o.owner, &format!("/v1/payroll/runs/{run}"))
            .await
            .body["payslips"]
            .as_array()
            .unwrap()
            .len(),
        2
    );
    assert_eq!(
        o.get(&o.stranger, &format!("/v1/payroll/runs/{run}"))
            .await
            .status,
        StatusCode::NOT_FOUND
    );
    // A draft goes: its hand-added line can be taken back first, a salary line cannot.
    let february_id = february.body["run"]["id"].as_str().unwrap();
    let line_id = february.body["payslips"][0]["lines"][0]["id"]
        .as_str()
        .unwrap();
    assert_eq!(
        send(
            &o.w,
            "DELETE",
            &format!("/v1/payroll/runs/{february_id}/lines/{line_id}"),
            &o.owner,
            &[],
            None
        )
        .await
        .body["detail"],
        "Only a line added by hand can be taken back."
    );
    let removed = send(
        &o.w,
        "DELETE",
        &format!("/v1/payroll/runs/{february_id}"),
        &o.owner,
        &[],
        None,
    )
    .await;
    assert_eq!(removed.status, StatusCode::OK);
    assert_eq!(removed.body["runs"].as_array().unwrap().len(), 1);
    assert_eq!(
        o.teacher_delete_is_refused(february_id).await,
        StatusCode::FORBIDDEN
    );
}

impl Office {
    async fn teacher_delete_is_refused(&self, run: &str) -> StatusCode {
        send(
            &self.w,
            "DELETE",
            &format!("/v1/payroll/runs/{run}"),
            &self.teacher,
            &[],
            None,
        )
        .await
        .status
    }
}

async fn a_hand_line_comes_back_out(o: &Office) {
    o.salaries().await;
    let run = o.run(&o.owner).await;
    let detail = o.get(&o.owner, &format!("/v1/payroll/runs/{run}")).await;
    let slip = detail.body["payslips"][0]["id"]
        .as_str()
        .unwrap()
        .to_owned();
    let before = detail.body["payslips"][0]["net"].as_i64().unwrap();
    let added = o
        .post(
            &o.owner,
            &format!("/v1/payroll/runs/{run}/lines"),
            &json!({"slipId": slip, "kind": "earning", "label": "Bonus", "amount": 10_000}),
        )
        .await;
    let line = added.body["payslips"][0]["lines"]
        .as_array()
        .unwrap()
        .iter()
        .find(|l| l["label"] == "Bonus")
        .unwrap()["id"]
        .as_str()
        .unwrap()
        .to_owned();
    assert_eq!(
        added.body["payslips"][0]["net"].as_i64().unwrap(),
        before + 10_000
    );
    let back = send(
        &o.w,
        "DELETE",
        &format!("/v1/payroll/runs/{run}/lines/{line}"),
        &o.owner,
        &[],
        None,
    )
    .await;
    assert_eq!(back.body["payslips"][0]["net"].as_i64().unwrap(), before);
    for (body, said) in [
        (
            json!({"slipId": "nope", "kind": "earning", "label": "x", "amount": 1}),
            "That payslip is not part of this run.",
        ),
        (
            json!({"slipId": slip, "kind": "earning", "label": "   ", "amount": 1}),
            "Give the line a name.",
        ),
        (
            json!({"slipId": slip, "kind": "earning", "label": "x", "amount": 5_000_000_000_i64}),
            "Give the amount as a whole number of minor units.",
        ),
    ] {
        assert_eq!(
            o.post(&o.owner, &format!("/v1/payroll/runs/{run}/lines"), &body)
                .await
                .body["detail"],
            said
        );
    }
}

async fn a_retried_step_answers_the_same(o: &Office) {
    o.salaries().await;
    let first = o
        .keyed(
            &o.owner,
            "/v1/payroll/runs",
            "prepare-jan-0001",
            Some(&january()),
        )
        .await;
    assert_eq!(first.status, StatusCode::CREATED);
    let run = first.body["run"]["id"].as_str().unwrap().to_owned();
    let again = o
        .keyed(
            &o.owner,
            "/v1/payroll/runs",
            "prepare-jan-0001",
            Some(&january()),
        )
        .await;
    assert_eq!(
        (
            again.status,
            again
                .headers
                .get("idempotent-replay")
                .map(|v| v.to_str().unwrap().to_owned())
        ),
        (StatusCode::OK, Some("true".into()))
    );
    assert_eq!(again.body["run"]["id"], run.as_str());
    assert_eq!(o.w.count("select count(*) from pay_run").await, 1);
    let other = o
        .keyed(
            &o.owner,
            "/v1/payroll/runs",
            "prepare-jan-0001",
            Some(&json!({"year": 2026, "month": 2})),
        )
        .await;
    assert_eq!(
        (other.status, other.code()),
        (StatusCode::CONFLICT, "idempotency-key-reused")
    );
    assert_eq!(
        o.keyed(&o.owner, "/v1/payroll/runs", "short", Some(&january()))
            .await
            .status,
        StatusCode::BAD_REQUEST
    );

    let path = format!("/v1/payroll/runs/{run}/review");
    let reviewed = o.keyed(&o.c, &path, "review-jan-0001", None).await;
    assert_eq!(reviewed.body["run"]["status"], "reviewed");
    let replay = o.keyed(&o.c, &path, "review-jan-0001", None).await;
    assert_eq!(
        (replay.status, replay.body["run"]["status"].as_str()),
        (StatusCode::OK, Some("reviewed"))
    );
    assert_eq!(replay.headers.get("idempotent-replay").unwrap(), "true");
    assert_eq!(
        o.step(&o.c, &run, "review").await.body["detail"],
        "That run has already been reviewed.",
        "without a key the legacy answer stands"
    );
    assert_eq!(o.w.count(&format!("select count(*) from record_activity where target_id = '{run}' and kind = 'payroll.run.reviewed'")).await, 1);

    // The same approval sent twice at once lands once; two people approving at once land once.
    sqlx::raw_sql(
        "create function slow_run() returns trigger language plpgsql as $$ begin
           if new.status = 'approved' then perform pg_sleep(0.4); end if; return new; end $$;
         create trigger slow_run before update on pay_run for each row execute function slow_run();",
    )
    .execute(&o.w.owner)
    .await
    .unwrap();
    let approve = format!("/v1/payroll/runs/{run}/approve");
    let both = join_all(2, |_| o.keyed(&o.d, &approve, "approve-jan-0001", None)).await;
    assert!(
        both.iter().all(|r| r.status == StatusCode::OK),
        "{:?}",
        both.iter().map(|r| &r.body).collect::<Vec<_>>()
    );
    assert_eq!(o.w.count(&format!("select count(*) from record_activity where target_id = '{run}' and kind = 'payroll.run.approved'")).await, 1);
    assert_eq!(
        o.w.count(&format!(
            "select count(*) from pay_run where id = '{run}' and approved_by_name = 'Person d'"
        ))
        .await,
        1
    );
    let february = o
        .post(
            &o.owner,
            "/v1/payroll/runs",
            &json!({"year": 2026, "month": 2}),
        )
        .await;
    let february = february.body["run"]["id"].as_str().unwrap().to_owned();
    assert_eq!(
        o.step(&o.c, &february, "review").await.status,
        StatusCode::OK
    );
    let feb = february.as_str();
    let race = join_all(2, |i| async move {
        o.step(if i == 0 { &o.b } else { &o.d }, feb, "approve")
            .await
    })
    .await;
    let mut statuses: Vec<u16> = race.iter().map(|r| r.status.as_u16()).collect();
    statuses.sort_unstable();
    assert_eq!(statuses, [200, 409]);
    assert_eq!(o.w.count(&format!("select count(*) from record_activity where target_id = '{february}' and kind = 'payroll.run.approved'")).await, 1);
}

async fn a_failure_undoes_the_whole_step(o: &Office) {
    o.salaries().await;
    let claim = o
        .post(
            &o.owner,
            "/v1/payroll/claims",
            &json!({"staffId": OMAR, "date": "2026-01-05", "label": "Taxi", "amount": 1_000}),
        )
        .await;
    let claim_id = claim.body["claims"][0]["id"].as_str().unwrap().to_owned();
    o.post(
        &o.b,
        &format!("/v1/payroll/claims/{claim_id}/decision"),
        &json!({"decision": "approved"}),
    )
    .await;
    let run = o.run(&o.owner).await;
    o.step(&o.c, &run, "review").await;
    o.step(&o.d, &run, "approve").await;
    sqlx::raw_sql(
        "create function refuse_paid() returns trigger language plpgsql as $$ begin
           if new.status = 'paid' then raise exception 'no payments today'; end if; return new; end $$;
         create trigger refuse_paid before update on reimbursement for each row execute function refuse_paid();",
    )
    .execute(&o.w.owner)
    .await
    .unwrap();
    let failed = o
        .keyed(
            &o.d,
            &format!("/v1/payroll/runs/{run}/post"),
            "post-jan-000001",
            Some(&json!({})),
        )
        .await;
    assert_eq!(failed.status, StatusCode::INTERNAL_SERVER_ERROR);
    assert!(
        !failed.body.to_string().contains("no payments today"),
        "the database's words stay in the log"
    );
    assert_eq!(o.w.count(&format!("select count(*) from pay_run where id = '{run}' and status = 'approved' and posted_by_id is null")).await, 1);
    assert_eq!(
        o.w.count("select count(*) from reimbursement where status = 'approved'")
            .await,
        1
    );
    assert_eq!(o.w.count(&format!("select count(*) from record_activity where target_id = '{run}' and kind = 'payroll.run.posted'")).await, 0);
    assert_eq!(
        o.w.count("select count(*) from idempotency_key where operation = 'payroll.run.post'")
            .await,
        0,
        "a failed send is not remembered"
    );
}

async fn claims(o: &Office) {
    let created = o
        .post(&o.owner, "/v1/payroll/claims", &json!({"staffId": NILA, "date": "2026-01-05", "label": "  Train   fare ", "amount": 4_000}))
        .await;
    assert_eq!(created.status, StatusCode::CREATED);
    let id = created.body["claims"][0]["id"].as_str().unwrap().to_owned();
    assert_eq!(created.body["claims"][0]["label"], "Train fare");
    for (body, said) in [
        (
            json!({"date": "2026-01-05", "label": "x", "amount": 1}),
            "Say who the claim is for.",
        ),
        (
            json!({"staffId": "nobody", "date": "2026-01-05", "label": "x", "amount": 1}),
            "That person is not on the staff list.",
        ),
        (
            json!({"staffId": NILA, "date": "2026-01-05", "label": "   ", "amount": 1}),
            "Give the line a name.",
        ),
        (
            json!({"staffId": NILA, "date": "2026-13-45", "label": "x", "amount": 1}),
            "Use a date written as YYYY-MM-DD.",
        ),
        (
            json!({"staffId": NILA, "date": "2026-01-05", "label": "x", "amount": 0}),
            "Give the amount as a whole number of minor units.",
        ),
    ] {
        assert_eq!(
            o.post(&o.owner, "/v1/payroll/claims", &body).await.body["detail"],
            said
        );
    }
    assert_eq!(
        o.post(
            &o.b,
            &format!("/v1/payroll/claims/{id}/decision"),
            &json!({"decision": "rejected", "note": "  no receipt "})
        )
        .await
        .status,
        StatusCode::OK
    );
    assert_eq!(
        o.get(&o.owner, "/v1/payroll/claims?status=rejected")
            .await
            .body["claims"][0]["decisionNote"],
        "no receipt"
    );
    assert_eq!(
        o.post(
            &o.c,
            &format!("/v1/payroll/claims/{id}/decision"),
            &json!({"decision": "approved"})
        )
        .await
        .status,
        StatusCode::CONFLICT
    );
    assert_eq!(
        o.post(
            &o.owner,
            &format!("/v1/payroll/claims/{id}/cancel"),
            &json!({})
        )
        .await
        .status,
        StatusCode::CONFLICT
    );
    assert_eq!(
        o.post(
            &o.stranger,
            &format!("/v1/payroll/claims/{id}/cancel"),
            &json!({})
        )
        .await
        .status,
        StatusCode::NOT_FOUND
    );
    let second = o
        .post(
            &o.owner,
            "/v1/payroll/claims",
            &json!({"staffId": NILA, "date": "2026-01-06", "label": "Parking", "amount": 500}),
        )
        .await;
    let second = second.body["claims"]
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["label"] == "Parking")
        .unwrap()["id"]
        .as_str()
        .unwrap()
        .to_owned();
    let cancelled = o
        .post(
            &o.owner,
            &format!("/v1/payroll/claims/{second}/cancel"),
            &json!({}),
        )
        .await;
    assert_eq!(cancelled.status, StatusCode::OK);
    assert_eq!(cancelled.body["claims"].as_array().unwrap().len(), 1);
}

async fn my_own_pay_and_leave(o: &Office) {
    o.salaries().await;
    let casual = o.leave_type("Casual", true, 12).await;
    // B stands behind Nila: the account and the staff record share an address.
    let mine = o.get(&o.b, "/v1/payroll/my/summary").await;
    assert_eq!(mine.body["staff"]["id"], NILA);
    assert_eq!(mine.body["balances"][0]["granted"], 12);
    let asked = o
        .post(
            &o.b,
            "/v1/payroll/my/leave",
            &json!({"typeId": casual, "from": "2026-04-06", "to": "2026-04-07"}),
        )
        .await;
    assert_eq!(asked.status, StatusCode::CREATED, "{:?}", asked.body);
    assert_eq!(asked.body["requests"][0]["status"], "pending");
    assert_eq!(asked.body["requests"][0]["requestedByName"], "Person b");
    let id = asked.body["requests"][0]["id"].as_str().unwrap().to_owned();
    let theirs = o
        .ask(&o.owner, OMAR, &casual, "2026-04-08", "2026-04-08")
        .await;
    assert_eq!(
        o.post(
            &o.b,
            &format!("/v1/payroll/my/leave/{}/cancel", request_id(&theirs)),
            &json!({})
        )
        .await
        .body["detail"],
        "That leave request is not yours."
    );
    let back = o
        .post(
            &o.b,
            &format!("/v1/payroll/my/leave/{id}/cancel"),
            &json!({}),
        )
        .await;
    assert_eq!(
        back.body["requests"]
            .as_array()
            .unwrap()
            .iter()
            .find(|r| r["id"] == id.as_str())
            .unwrap()["status"],
        "cancelled"
    );
    let claim = o
        .post(
            &o.b,
            "/v1/payroll/my/claims",
            &json!({"staffId": OMAR, "date": "2026-01-05", "label": "Book", "amount": 900}),
        )
        .await;
    assert_eq!(claim.status, StatusCode::CREATED);
    assert_eq!(
        claim.body["claims"][0]["staffId"], NILA,
        "a claim of one's own, whoever the body names"
    );
    assert_eq!(claim.body["claims"][0]["staffName"], "");
    let someone = o
        .post(
            &o.owner,
            "/v1/payroll/claims",
            &json!({"staffId": OMAR, "date": "2026-01-05", "label": "Tea", "amount": 100}),
        )
        .await;
    let someone = someone.body["claims"]
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["label"] == "Tea")
        .unwrap()["id"]
        .as_str()
        .unwrap()
        .to_owned();
    assert_eq!(
        o.post(
            &o.b,
            &format!("/v1/payroll/my/claims/{someone}/cancel"),
            &json!({})
        )
        .await
        .body["detail"],
        "That claim is not yours."
    );
    let own = claim.body["claims"][0]["id"].as_str().unwrap();
    assert_eq!(
        o.post(
            &o.b,
            &format!("/v1/payroll/my/claims/{own}/cancel"),
            &json!({})
        )
        .await
        .body["claims"]
            .as_array()
            .unwrap()
            .len(),
        0
    );
    assert_eq!(
        o.post(
            &o.teacher,
            "/v1/payroll/my/claims",
            &json!({"date": "2026-01-05", "label": "x", "amount": 1})
        )
        .await
        .body["detail"],
        "You are not on the staff list yet."
    );
    // Only posted payslips show.
    let run = o.run(&o.owner).await;
    assert_eq!(
        o.get(&o.b, "/v1/payroll/my/summary").await.body["payslips"]
            .as_array()
            .unwrap()
            .len(),
        0
    );
    for (who, step) in [(&o.c, "review"), (&o.d, "approve"), (&o.d, "post")] {
        o.step(who, &run, step).await;
    }
    let after = o.get(&o.b, "/v1/payroll/my/summary").await;
    assert_eq!(after.body["payslips"].as_array().unwrap().len(), 1);
    assert_eq!(after.body["payslips"][0]["staffId"], NILA);
    assert_eq!(after.body["payslips"][0]["month"], 1);
    let _ = &o.b_member;
}

async fn the_application_isolates_on_its_own(o: &Office) {
    o.salaries().await;
    let run = o.run(&o.owner).await;
    let free = o.w.without_rls();
    // Without row-level security the stranger still sees nothing of this institution.
    for path in [
        format!("/v1/payroll/runs/{run}"),
        format!("/v1/payroll/structures/{NILA}"),
    ] {
        assert_eq!(
            send(&free, "GET", &path, &o.stranger, &[], None)
                .await
                .status,
            StatusCode::NOT_FOUND,
            "{path}"
        );
    }
    assert_eq!(
        send(&free, "GET", "/v1/payroll/runs", &o.stranger, &[], None)
            .await
            .body["runs"]
            .as_array()
            .unwrap()
            .len(),
        0
    );
    assert_eq!(
        send(
            &free,
            "POST",
            &format!("/v1/payroll/runs/{run}/review"),
            &o.stranger,
            &[],
            Some(&json!({}))
        )
        .await
        .status,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        send(
            &free,
            "GET",
            "/v1/payroll/structures",
            &o.stranger,
            &[],
            None
        )
        .await
        .body["staff"]
            .as_array()
            .unwrap()
            .len(),
        0
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn payroll_end_to_end() {
    let server = TempPostgres::start()
        .await
        .expect("start the throwaway PostgreSQL");
    macro_rules! case {
        ($name:ident) => {{
            let o = office(&server).await;
            $name(&o).await;
        }};
    }
    case!(who_reaches_the_office);
    case!(salary_versions);
    case!(leave);
    case!(two_overlapping_approvals_at_once);
    case!(staff_time);
    case!(the_pay_run);
    case!(a_hand_line_comes_back_out);
    case!(a_retried_step_answers_the_same);
    case!(a_failure_undoes_the_whole_step);
    case!(claims);
    case!(my_own_pay_and_leave);
    case!(the_application_isolates_on_its_own);
}
