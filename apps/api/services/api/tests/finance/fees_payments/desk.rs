//! The fee desk beyond taking money: reconciliation, voiding, the two-person refund, the receipts
//! list and the headline figures. Each case mirrors a scenario of the legacy `finance.e2e-spec.ts`,
//! driven over HTTP instead of through the service classes.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::too_many_lines
)]

use http::StatusCode;
use serde_json::{Value, json};

use super::{B, Fixture, money::futures_join, pay};

const PAYMENTS: &str = "/v1/fees/payments";

async fn paid(f: &Fixture, amount: i64) -> Value {
    let reply = f
        .world
        .post(PAYMENTS, &f.accountant, &pay(&f.student, amount))
        .await;
    assert_eq!(reply.status, StatusCode::CREATED, "{}", reply.body);
    reply.body["receipt"].clone()
}

fn id(receipt: &Value) -> &str {
    receipt["id"].as_str().unwrap()
}

pub(crate) async fn reconciliation(f: &Fixture) {
    let w = &f.world;
    let receipt = paid(f, 4_000).await;
    let before = w.get("/v1/fees/reconciliation", &f.accountant).await.body;
    assert_eq!(before["unreconciled"], json!({"count": 1, "amount": 4_000}));
    assert_eq!(before["pendingRefunds"], json!({"count": 0, "amount": 0}));

    let url = format!("{PAYMENTS}/{}/reconcile", id(&receipt));
    let matched = w
        .post(&url, &f.accountant, &json!({"reference": "  Till \n 4 "}))
        .await;
    assert_eq!(matched.status, StatusCode::OK, "{}", matched.body);
    let m = &matched.body["receipt"];
    assert_eq!(
        m["reconciledOn"], before["today"],
        "matched today, in the institution's time zone"
    );
    assert_eq!(m["reconciledByName"], "Person accountant");
    assert_eq!(m["reconcileReference"], "Till 4");

    let again = w.post(&url, &f.accountant, &json!({})).await;
    assert_eq!(
        (again.status, again.code()),
        (StatusCode::CONFLICT, "reconciled")
    );
    let after = w.get("/v1/fees/reconciliation", &f.accountant).await.body;
    assert_eq!(after["unreconciled"], json!({"count": 0, "amount": 0}));
    assert_eq!(after["week"], json!({"count": 0, "amount": 0}));
    assert_eq!(after["currency"], before["currency"]);

    // Taking it back out works once, and asking again changes nothing.
    let out = w.call("DELETE", &url, Some(&f.accountant), &[], None).await;
    assert_eq!(out.status, StatusCode::OK);
    assert_eq!(out.body["receipt"]["reconciledOn"], Value::Null);
    assert_eq!(out.body["receipt"]["reconcileReference"], "");
    let twice = w.call("DELETE", &url, Some(&f.accountant), &[], None).await;
    assert_eq!(
        (twice.status, twice.body["receipt"]["reconciledOn"].clone()),
        (StatusCode::OK, Value::Null)
    );
    let summary = w.get("/v1/fees/reconciliation", &f.accountant).await.body;
    assert_eq!(
        summary["unreconciled"],
        json!({"count": 1, "amount": 4_000})
    );
    assert_eq!(
        summary["week"]["count"], 1,
        "paid today, so it is this week's"
    );

    // Money from an earlier week is in the backlog but not in this week's figure.
    let today = before["today"].as_str().unwrap();
    let old_day = domain_core::calendar::add_days(today, -14).unwrap();
    let old = w
        .post(
            PAYMENTS,
            &f.accountant,
            &json!({"studentId": f.student, "amount": 500, "method": "cash", "paidOn": old_day}),
        )
        .await;
    assert_eq!(old.status, StatusCode::CREATED, "{}", old.body);
    let split = w.get("/v1/fees/reconciliation", &f.accountant).await.body;
    assert_eq!(split["unreconciled"], json!({"count": 2, "amount": 4_500}));
    assert_eq!(split["week"], json!({"count": 1, "amount": 4_000}));
    assert!(
        split["weekFrom"].as_str().unwrap() <= today && today <= split["weekTo"].as_str().unwrap()
    );

    // The timeline recorded both, in the same transaction as the change.
    assert_eq!(w.count("select count(*) from record_activity where kind in ('fee.reconciled', 'fee.reconciliation.removed')").await, 2);
    assert_eq!(
        w.count("select count(*) from record_activity where summary like '%Till 4%'")
            .await,
        1
    );

    // A malformed id is a missing record; another institution's receipt is too; a parent may not.
    assert_eq!(
        w.post(
            &format!("{PAYMENTS}/nope/reconcile"),
            &f.accountant,
            &json!({})
        )
        .await
        .status,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        w.post(&url, &f.owner_b, &json!({})).await.status,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        w.post(&url, &f.guardian, &json!({})).await.status,
        StatusCode::FORBIDDEN
    );
    let long = w
        .post(&url, &f.accountant, &json!({"reference": "x".repeat(81)}))
        .await;
    assert_eq!(
        long.body["detail"],
        "Keep the reference under 80 characters."
    );
}

pub(crate) async fn voiding(f: &Fixture) {
    let w = &f.world;
    // A voided receipt leaves the backlog and cannot be matched.
    let first = paid(f, 4_000).await;
    let void = format!("{PAYMENTS}/{}/void", id(&first));
    let short = w.post(&void, &f.accountant, &json!({"reason": "no"})).await;
    assert_eq!(
        (short.status, short.body["detail"].as_str().unwrap()),
        (
            StatusCode::BAD_REQUEST,
            "Say why this payment is being voided."
        )
    );
    assert_eq!(
        w.post(&void, &f.accountant, &json!({})).await.status,
        StatusCode::BAD_REQUEST
    );
    assert_eq!(
        w.post(&void, &f.accountant, &json!({"reason": 5}))
            .await
            .body["detail"],
        "reason must be a string"
    );
    assert_eq!(
        w.post(&void, &f.teacher, &json!({"reason": "Entered twice"}))
            .await
            .status,
        StatusCode::FORBIDDEN
    );

    let voided = w
        .post(&void, &f.accountant, &json!({"reason": "Entered twice"}))
        .await;
    assert_eq!(voided.status, StatusCode::OK, "{}", voided.body);
    let v = &voided.body["receipt"];
    assert!(v["voidedAt"].as_str().is_some_and(|t| t.ends_with('Z')));
    assert_eq!(
        (v["voidedByName"].as_str(), v["voidReason"].as_str()),
        (Some("Person accountant"), Some("Entered twice"))
    );
    assert_eq!(
        v["voidedOn"],
        w.get("/v1/fees/reconciliation", &f.accountant).await.body["today"]
    );
    let again = w
        .post(&void, &f.accountant, &json!({"reason": "Entered twice"}))
        .await;
    assert_eq!(
        (again.status, again.code()),
        (StatusCode::CONFLICT, "already-voided")
    );

    let backlog = w.get("/v1/fees/reconciliation", &f.accountant).await.body;
    assert_eq!(backlog["unreconciled"], json!({"count": 0, "amount": 0}));
    let reconcile = w
        .post(
            &format!("{PAYMENTS}/{}/reconcile", id(&first)),
            &f.accountant,
            &json!({}),
        )
        .await;
    assert_eq!(reconcile.status, StatusCode::CONFLICT);
    // Its dues came back: the whole 7000 can be paid again.
    assert_eq!(
        w.post(PAYMENTS, &f.accountant, &pay(&f.student, 7_000))
            .await
            .status,
        StatusCode::CREATED
    );
    assert_eq!(
        w.count("select count(*) from record_activity where kind = 'fee.voided'")
            .await,
        1
    );

    // A matched receipt cannot be voided until it is taken back out.
    let matched = paid_after_clear(f).await;
    let url = format!("{PAYMENTS}/{}", id(&matched));
    w.post(
        &format!("{url}/reconcile"),
        &f.accountant,
        &json!({"reference": "Deposit 2"}),
    )
    .await;
    let blocked = w
        .post(
            &format!("{url}/void"),
            &f.accountant,
            &json!({"reason": "Entered twice"}),
        )
        .await;
    assert_eq!(
        (blocked.status, blocked.code()),
        (StatusCode::CONFLICT, "reconciled")
    );
    w.call(
        "DELETE",
        &format!("{url}/reconcile"),
        Some(&f.accountant),
        &[],
        None,
    )
    .await;
    assert_eq!(
        w.post(
            &format!("{url}/void"),
            &f.accountant,
            &json!({"reason": "Entered twice"})
        )
        .await
        .status,
        StatusCode::OK
    );
}

/// Voids whatever is outstanding so a fresh payment can be made against the same dues.
async fn paid_after_clear(f: &Fixture) -> Value {
    let w = &f.world;
    sqlx::query("update fee_payment set voided_at = now() at time zone 'utc', voided_by_name = 'x', void_reason = 'reset' where voided_at is null")
        .execute(&w.owner)
        .await
        .unwrap();
    paid(f, 4_000).await
}

async fn second_decides(f: &Fixture, refund_id: &str, body: &Value) -> super::support::Reply {
    f.world
        .post(
            &format!("/v1/fees/refunds/{refund_id}/decision"),
            &f.second,
            body,
        )
        .await
}

async fn ask(f: &Fixture, receipt: &Value, amount: i64, reason: &str) -> super::support::Reply {
    f.world
        .post(
            &format!("{PAYMENTS}/{}/refunds", id(receipt)),
            &f.accountant,
            &json!({"amount": amount, "reason": reason}),
        )
        .await
}

pub(crate) async fn refunds_wait_for_a_second_person(f: &Fixture) {
    let w = &f.world;
    let receipt = paid(f, 4_000).await;
    let asked = ask(f, &receipt, 1_000, "Sibling discount").await;
    assert_eq!(asked.status, StatusCode::OK, "{}", asked.body);
    let r = &asked.body["receipt"];
    assert_eq!(r["refunds"].as_array().unwrap().len(), 1);
    let refund = &r["refunds"][0];
    assert_eq!(
        (refund["status"].as_str(), refund["amount"].as_i64()),
        (Some("pending"), Some(1_000))
    );
    assert_eq!(refund["raisedById"], f.accountant_member.as_str());
    assert_eq!(
        (refund["decidedOn"].clone(), r["refundable"].clone()),
        (Value::Null, json!(4_000))
    );
    let refund_id = refund["id"].as_str().unwrap().to_owned();
    assert_eq!(
        w.get("/v1/fees/reconciliation", &f.accountant).await.body["pendingRefunds"],
        json!({"count": 1, "amount": 1_000})
    );

    assert_eq!(
        ask(f, &receipt, 5_000, "More than was taken").await.status,
        StatusCode::BAD_REQUEST
    );
    // Whoever asked cannot answer.
    let same = w
        .post(
            &format!("/v1/fees/refunds/{refund_id}/decision"),
            &f.accountant,
            &json!({"decision": "approve"}),
        )
        .await;
    assert_eq!(
        (same.status, same.code()),
        (StatusCode::CONFLICT, "same-person")
    );
    assert_eq!(
        w.post(
            &format!("/v1/fees/refunds/{refund_id}/decision"),
            &f.teacher,
            &json!({"decision": "approve"})
        )
        .await
        .status,
        StatusCode::FORBIDDEN
    );
    let bad = second_decides(f, &refund_id, &json!({"decision": "maybe"})).await;
    assert_eq!(bad.body["detail"], "Approve or decline the refund.");

    let decided = second_decides(
        f,
        &refund_id,
        &json!({"decision": "approve", "note": "Agreed at the desk"}),
    )
    .await;
    assert_eq!(decided.status, StatusCode::OK, "{}", decided.body);
    let d = &decided.body["receipt"];
    assert_eq!(d["refundable"], 3_000);
    assert_eq!(d["refunds"][0]["status"], "approved");
    assert_eq!(d["refunds"][0]["decisionNote"], "Agreed at the desk");
    assert_eq!(d["refunds"][0]["decidedByName"], "Person second");
    assert!(d["refunds"][0]["decidedOn"].as_str().is_some());
    assert_eq!(
        w.get("/v1/fees/reconciliation", &f.accountant).await.body["pendingRefunds"],
        json!({"count": 0, "amount": 0})
    );

    let late = second_decides(f, &refund_id, &json!({"decision": "reject"})).await;
    assert_eq!(
        (late.status, late.code()),
        (StatusCode::CONFLICT, "decided")
    );
    let void = w
        .post(
            &format!("{PAYMENTS}/{}/void", id(&receipt)),
            &f.accountant,
            &json!({"reason": "Entered twice"}),
        )
        .await;
    assert_eq!(
        (void.status, void.code()),
        (StatusCode::CONFLICT, "has-refund")
    );
    assert_eq!(w.count("select count(*) from record_activity where kind in ('fee.refund.requested', 'fee.refund.approved')").await, 2);
}

pub(crate) async fn refunds_in_pieces(f: &Fixture) {
    let receipt = paid(f, 4_000).await;
    let first = ask(f, &receipt, 3_000, "Overpaid term").await.body["receipt"]["refunds"][0]["id"]
        .as_str()
        .unwrap()
        .to_owned();
    assert_eq!(
        second_decides(f, &first, &json!({"decision": "approve"}))
            .await
            .body["receipt"]["refundable"],
        1_000
    );
    assert_eq!(
        ask(f, &receipt, 1_500, "The rest").await.status,
        StatusCode::BAD_REQUEST
    );
    let rest = ask(f, &receipt, 1_000, "The rest").await;
    assert_eq!(rest.status, StatusCode::OK);
    assert_eq!(
        rest.body["receipt"]["refundable"], 1_000,
        "only approved refunds reduce it"
    );
    // A rejected refund frees nothing and takes nothing.
    let waiting = rest.body["receipt"]["refunds"][1]["id"]
        .as_str()
        .unwrap()
        .to_owned();
    let declined = second_decides(
        f,
        &waiting,
        &json!({"decision": "reject", "note": "Not needed"}),
    )
    .await;
    assert_eq!(declined.body["receipt"]["refunds"][1]["status"], "rejected");
    assert_eq!(declined.body["receipt"]["refundable"], 1_000);
    assert_eq!(
        ask(f, &receipt, 1_000, "Try again").await.status,
        StatusCode::OK
    );
}

pub(crate) async fn refunds_racing(f: &Fixture) {
    let receipt = paid(f, 4_000).await;
    let body = json!({"amount": 3_000, "reason": "Two desks at once"});
    let url = format!("{PAYMENTS}/{}/refunds", id(&receipt));
    let replies = futures_join(2, |_| f.world.post(&url, &f.accountant, &body)).await;
    let accepted = replies
        .iter()
        .filter(|r| r.status == StatusCode::OK)
        .count();
    let refused = replies
        .iter()
        .filter(|r| r.status == StatusCode::BAD_REQUEST)
        .count();
    assert_eq!(
        (accepted, refused),
        (1, 1),
        "{:?}",
        replies.iter().map(|r| r.status).collect::<Vec<_>>()
    );
    assert_eq!(f.world.count("select count(*) from fee_refund").await, 1);
    assert_eq!(
        ask(f, &receipt, 1_000, "What is left").await.status,
        StatusCode::OK
    );
    assert_eq!(
        ask(f, &receipt, 1, "Nothing left").await.status,
        StatusCode::BAD_REQUEST
    );
}

pub(crate) async fn refund_edges(f: &Fixture) {
    let w = &f.world;
    let receipt = paid(f, 4_000).await;
    // Another institution's receipt does not exist for it.
    let theirs = w
        .post(
            &format!("{PAYMENTS}/{}/refunds", id(&receipt)),
            &f.owner_b,
            &json!({"amount": 1_000, "reason": "Not theirs"}),
        )
        .await;
    assert_eq!(theirs.status, StatusCode::NOT_FOUND);
    w.student(B, 77).await;
    for (body, message) in [
        (
            json!({"reason": "Because"}),
            "Enter the amount to send back.",
        ),
        (
            json!({"amount": 0, "reason": "Because"}),
            "Enter the amount to send back.",
        ),
        (
            json!({"amount": 1.5, "reason": "Because"}),
            "Enter the amount to send back.",
        ),
        (json!({"amount": 100}), "Say why the money is going back."),
        (
            json!({"amount": 100, "reason": "   "}),
            "Say why the money is going back.",
        ),
        (
            json!({"amount": 100, "reason": "no"}),
            "Say why the money is going back.",
        ),
        (
            json!({"amount": 100, "reason": "x".repeat(201)}),
            "Keep the reason under 200 characters.",
        ),
    ] {
        let reply = w
            .post(
                &format!("{PAYMENTS}/{}/refunds", id(&receipt)),
                &f.accountant,
                &body,
            )
            .await;
        assert_eq!(
            (reply.status, reply.body["detail"].as_str().unwrap()),
            (StatusCode::BAD_REQUEST, message),
            "{body}"
        );
    }
    let unknown = w
        .post(
            "/v1/fees/refunds/00000000-0000-4000-8000-0000000000ab/decision",
            &f.second,
            &json!({"decision": "approve"}),
        )
        .await;
    assert_eq!(
        (unknown.status, unknown.body["detail"].as_str().unwrap()),
        (StatusCode::NOT_FOUND, "That refund was not found.")
    );
    // A voided receipt has nothing to refund.
    w.post(
        &format!("{PAYMENTS}/{}/void", id(&receipt)),
        &f.accountant,
        &json!({"reason": "Entered twice"}),
    )
    .await;
    let after = ask(f, &receipt, 1_000, "After the fact").await;
    assert_eq!(
        (after.status, after.code()),
        (StatusCode::CONFLICT, "voided")
    );
}

pub(crate) async fn listing_and_figures(f: &Fixture) {
    let w = &f.world;
    paid(f, 1_000).await;
    let cheque = w.post(PAYMENTS, &f.accountant, &json!({"studentId": f.student, "amount": 2_000, "method": "cheque", "reference": "CHQ-777"})).await.body["receipt"].clone();
    w.post(
        &format!("{PAYMENTS}/{}/void", id(&cheque)),
        &f.accountant,
        &json!({"reason": "Bounced"}),
    )
    .await;
    w.post(
        PAYMENTS,
        &f.accountant,
        &json!({"studentId": f.student, "amount": 500, "method": "card"}),
    )
    .await;

    let list = w.get(PAYMENTS, &f.accountant).await.body;
    let numbers: Vec<i64> = list["payments"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| p["receiptNumber"].as_i64().unwrap())
        .collect();
    assert_eq!(numbers, [3, 2, 1], "newest first");
    assert_eq!(
        (list["total"].clone(), list["collected"].clone()),
        (json!(3), json!(1_500)),
        "voided money is not collected"
    );
    assert_eq!(list["currency"], "USD");
    assert!(list["payments"][1]["voidedAt"].as_str().is_some());

    for (query, want) in [
        ("method=cheque", vec![2]),
        ("status=voided", vec![2]),
        ("status=valid", vec![3, 1]),
        ("q=CHQ", vec![2]),
        ("q=chq-777", vec![2]),
        ("q=R-3", vec![3]),
        ("q=r2", vec![2]),
        ("q=Student1", vec![3, 2, 1]),
        ("q=A-1", vec![3, 2, 1]),
        ("q=%25", vec![]),
        ("q=nobody", vec![]),
        ("from=2000-01-01&to=2100-12-31", vec![3, 2, 1]),
        ("from=2100-12-31", vec![]),
        ("from=1999-01-01", vec![3, 2, 1]),
        ("limit=1", vec![3]),
        ("limit=1&offset=1", vec![2]),
        ("limit=2&offset=2", vec![1]),
        ("offset=5", vec![]),
    ] {
        let got = w.get(&format!("{PAYMENTS}?{query}"), &f.accountant).await;
        let seen: Vec<i64> = got.body["payments"]
            .as_array()
            .unwrap()
            .iter()
            .map(|p| p["receiptNumber"].as_i64().unwrap())
            .collect();
        assert_eq!(seen, want, "{query}");
    }
    let paged = w
        .get(&format!("{PAYMENTS}?limit=1"), &f.accountant)
        .await
        .body;
    assert_eq!(paged["total"], 3, "total counts every match, not the page");
    for (query, message) in [
        (
            "method=barter",
            "method must be one of the following values: cash, cheque, bank-transfer, card, online, other",
        ),
        (
            "status=gone",
            "status must be one of the following values: valid, voided",
        ),
        ("from=yesterday", "Use a date written as YYYY-MM-DD."),
        ("limit=0", "limit must not be less than 1"),
        ("limit=201", "limit must not be greater than 200"),
        ("limit=1.5", "The page size must be a whole number."),
        ("offset=-1", "offset must not be less than 0"),
    ] {
        let got = w.get(&format!("{PAYMENTS}?{query}"), &f.accountant).await;
        assert_eq!(
            (got.status, got.body["detail"].as_str().unwrap()),
            (StatusCode::BAD_REQUEST, message),
            "{query}"
        );
    }
    let long = w
        .get(&format!("{PAYMENTS}?q={}", "x".repeat(81)), &f.accountant)
        .await;
    assert_eq!(long.body["detail"], "Search for at most 80 characters.");
    assert_eq!(
        w.get(PAYMENTS, &f.owner_b).await.body["total"],
        0,
        "another institution lists none of them"
    );
    assert_eq!(
        w.get(PAYMENTS, &f.teacher).await.status,
        StatusCode::FORBIDDEN
    );

    // The headline figures: 7000 billed, 1500 received (the voided 2000 gave its dues back).
    let figures = w.get("/v1/fees/summary", &f.accountant).await;
    assert_eq!(figures.status, StatusCode::OK, "{}", figures.body);
    let figs = &figures.body;
    assert_eq!(
        (
            figs["charged"].clone(),
            figs["collected"].clone(),
            figs["due"].clone()
        ),
        (json!(7_000), json!(1_500), json!(5_500))
    );
    assert_eq!(
        (
            figs["overdue"].clone(),
            figs["studentsOwing"].clone(),
            figs["collectedToday"].clone()
        ),
        (json!(5_500), json!(1), json!(1_500))
    );
    assert_eq!(figs["currency"], "USD");
    assert_eq!(
        w.get("/v1/fees/summary", &f.owner_b).await.body["charged"],
        0
    );
}

pub(crate) async fn bad_bodies(f: &Fixture) {
    let w = &f.world;
    let url = format!("{PAYMENTS}/00000000-0000-4000-8000-0000000000ab/void");
    for (content_type, body) in [
        (Some("application/json"), "{nope"),
        (Some("text/plain"), "{\"reason\":\"abc\"}"),
        (None, "{\"reason\":\"abc\"}"),
    ] {
        let mut request = http::Request::builder()
            .method("POST")
            .uri(&url)
            .header("cookie", &f.accountant);
        if let Some(t) = content_type {
            request = request.header("content-type", t);
        }
        let response = tower::ServiceExt::oneshot(
            w.router.clone(),
            request.body(axum::body::Body::from(body)).unwrap(),
        )
        .await
        .unwrap();
        assert_eq!(
            response.status(),
            StatusCode::BAD_REQUEST,
            "{content_type:?} {body}"
        );
        assert!(
            response.headers()["content-type"]
                .to_str()
                .unwrap()
                .starts_with("application/problem+json")
        );
    }
}
