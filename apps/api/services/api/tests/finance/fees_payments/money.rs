//! Cases of the fee receipt slice: money.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::too_many_lines
)]

use http::StatusCode;
use serde_json::{Value, json};

use super::{B, Fixture, pay};

pub(crate) async fn recording_a_payment(f: &Fixture) {
    let w = &f.world;
    // 5000 clears term 1 (3000, due first) and puts 2000 on term 2.
    let first = w.post("/v1/fees/payments", &f.accountant, &json!({"studentId": f.student, "amount": 5000, "method": "bank-transfer", "reference": "  TXN \n 9  "})).await;
    assert_eq!(first.status, StatusCode::CREATED, "{}", first.body);
    let receipt = &first.body["receipt"];
    assert_eq!(receipt["receiptNumber"], 1);
    assert_eq!(receipt["amount"], 5000);
    assert_eq!(receipt["reference"], "TXN 9");
    assert_eq!(receipt["studentName"], "Asha Student1");
    assert_eq!(receipt["className"], "Class 5");
    assert_eq!(receipt["admissionNumber"], "A-1");
    assert_eq!(receipt["receivedByName"], "Person accountant");
    assert_eq!(receipt["currency"], "USD");
    assert_eq!(
        receipt["lines"],
        json!([{"description": "Tuition term 1", "amount": 3000}, {"description": "Tuition term 2", "amount": 2000}])
    );

    let second = w
        .post("/v1/fees/payments", &f.accountant, &pay(&f.student, 1000))
        .await;
    assert_eq!(
        second.body["receipt"]["receiptNumber"], 2,
        "numbers run on with no gap"
    );

    // The receipt can be read back by the same institution.
    let id = receipt["id"].as_str().unwrap();
    let read = w
        .get(&format!("/v1/fees/payments/{id}"), &f.accountant)
        .await;
    assert_eq!(read.status, StatusCode::OK);
    assert_eq!(read.body["receipt"], first.body["receipt"]);

    // What it left behind: one payment, its lines, the audit entry and the announcement, all at once.
    assert_eq!(w.count("select count(*) from fee_payment").await, 2);
    assert_eq!(
        w.count("select sum(amount) from fee_payment_line").await,
        6000
    );
    let summary: String = sqlx::query_scalar(
        "select summary from record_activity where kind = 'fee.paid' order by created_at limit 1",
    )
    .fetch_one(&w.owner)
    .await
    .unwrap();
    assert_eq!(summary, "received $50.00 by bank transfer (receipt R-0001)");
    assert_eq!(w.count("select count(*) from outbox_event where topic = 'payment.recorded' and aggregate_type = 'fee_payment'").await, 2);
    let announced: Value =
        sqlx::query_scalar("select payload from outbox_event where topic = 'payment.recorded' order by created_at limit 1")
            .fetch_one(&w.owner)
            .await
            .unwrap();
    assert_eq!(announced["amount"], 5000);
    assert_eq!(announced["receiptNumber"], 1);
    assert_eq!(announced["studentSourcedId"], f.student);
    // The balance is now 1000 on term 2: a payment of 1001 is more than is due; 1000 clears it.
    let over = w
        .post("/v1/fees/payments", &f.accountant, &pay(&f.student, 1001))
        .await;
    assert_eq!(
        (over.status, over.body["detail"].as_str().unwrap()),
        (
            StatusCode::BAD_REQUEST,
            "That is more than is due on those charges."
        )
    );
    assert_eq!(
        w.post("/v1/fees/payments", &f.accountant, &pay(&f.student, 1000))
            .await
            .status,
        StatusCode::CREATED
    );
    let nothing = w
        .post("/v1/fees/payments", &f.accountant, &pay(&f.student, 1))
        .await;
    assert_eq!(nothing.body["detail"], "Nothing is due on those charges.");
}

pub(crate) async fn rules_and_messages(f: &Fixture) {
    let w = &f.world;
    let future = w
        .post(
            "/v1/fees/payments",
            &f.accountant,
            &json!({"studentId": f.student, "amount": 1, "method": "cash", "paidOn": "2099-01-01"}),
        )
        .await;
    assert_eq!(
        future.body["detail"],
        "The payment date cannot be in the future."
    );
    let unknown = w
        .post(
            "/v1/fees/payments",
            &f.accountant,
            &pay("00000000-0000-4000-8000-0000000000ff", 1),
        )
        .await;
    assert_eq!(
        (unknown.status, unknown.body["detail"].as_str().unwrap()),
        (StatusCode::NOT_FOUND, "That {person} was not found.")
    );
    for (body, message) in [
        (
            json!({"studentId": "x", "amount": 1, "method": "cash"}),
            "Choose the {person}.",
        ),
        (
            json!({"studentId": f.student, "amount": 0, "method": "cash"}),
            "Enter the amount received.",
        ),
        (
            json!({"studentId": f.student, "amount": 1, "method": "barter"}),
            "Choose how it was paid.",
        ),
    ] {
        let reply = w.post("/v1/fees/payments", &f.accountant, &body).await;
        assert_eq!(
            (
                reply.status,
                reply.code(),
                reply.body["detail"].as_str().unwrap()
            ),
            (StatusCode::BAD_REQUEST, "validation", message)
        );
        assert_eq!(
            reply.body["message"], reply.body["detail"],
            "the legacy member the web client reads"
        );
    }
    let oversized = w
        .call(
            "POST",
            "/v1/fees/payments",
            Some(&f.accountant),
            &[],
            Some(&json!({"note": "x".repeat(70_000)})),
        )
        .await;
    assert_eq!(oversized.status, StatusCode::PAYLOAD_TOO_LARGE);
    let not_json = {
        use axum::body::Body;
        use tower::ServiceExt;
        let request = http::Request::builder()
            .method("POST")
            .uri("/v1/fees/payments")
            .header("cookie", &f.accountant)
            .header("content-type", "application/json")
            .body(Body::from("{nope"))
            .unwrap();
        w.router.clone().oneshot(request).await.unwrap().status()
    };
    assert!(not_json.is_client_error());
    assert_eq!(
        w.count("select count(*) from fee_payment").await,
        0,
        "no refused request left anything behind"
    );
}

pub(crate) async fn a_retry_is_not_a_second_payment(f: &Fixture) {
    let w = &f.world;
    let body = json!({"studentId": f.student, "amount": 700, "method": "cash", "clientRequestId": "attempt-0001"});
    let first = w.post("/v1/fees/payments", &f.accountant, &body).await;
    assert_eq!(first.status, StatusCode::CREATED);
    let again = w.post("/v1/fees/payments", &f.accountant, &body).await;
    assert_eq!(
        (
            again.status,
            again
                .headers
                .get("idempotent-replay")
                .map(|v| v.to_str().unwrap())
        ),
        (StatusCode::OK, Some("true"))
    );
    assert_eq!(again.body["receipt"], first.body["receipt"]);
    assert_eq!(w.count("select count(*) from fee_payment").await, 1);
    assert_eq!(
        w.count("select last from fee_receipt_counter").await,
        1,
        "the retry took no receipt number"
    );

    // The same key for a different payment is not a retry.
    let different = w.post("/v1/fees/payments", &f.accountant, &json!({"studentId": f.student, "amount": 701, "method": "cash", "clientRequestId": "attempt-0001"})).await;
    assert_eq!(
        (different.status, different.code()),
        (StatusCode::CONFLICT, "idempotency-key-reused")
    );
    assert_eq!(w.count("select count(*) from fee_payment").await, 1);
    // The header form names the same attempt.
    let by_header = w
        .call(
            "POST",
            "/v1/fees/payments",
            Some(&f.accountant),
            &[("idempotency-key", "attempt-0001")],
            Some(&pay(&f.student, 700)),
        )
        .await;
    assert_eq!(by_header.status, StatusCode::OK);
    // A key is scoped to its institution: B can use the very same text.
    let b_student = w.student(B, 9).await;
    w.charge(B, &b_student, 9, "B fee", 900, "2026-03-01").await;
    let in_b = w.post("/v1/fees/payments", &f.owner_b, &json!({"studentId": b_student, "amount": 700, "method": "cash", "clientRequestId": "attempt-0001"})).await;
    assert_eq!(in_b.status, StatusCode::CREATED);

    // Eight copies of one attempt arriving together create one payment between them.
    let racing = json!({"studentId": f.student, "amount": 100, "method": "cash", "clientRequestId": "attempt-race-1"});
    let replies = futures_join(8, |_| w.post("/v1/fees/payments", &f.accountant, &racing)).await;
    let created = replies
        .iter()
        .filter(|r| r.status == StatusCode::CREATED)
        .count();
    let replayed = replies
        .iter()
        .filter(|r| r.status == StatusCode::OK)
        .count();
    assert_eq!(
        (created, replayed),
        (1, 7),
        "{:?}",
        replies.iter().map(|r| r.status).collect::<Vec<_>>()
    );
    assert_eq!(
        w.count("select count(*) from fee_payment where amount = 100")
            .await,
        1
    );
    let ids: std::collections::HashSet<_> = replies
        .iter()
        .map(|r| r.body["receipt"]["id"].as_str().unwrap().to_owned())
        .collect();
    assert_eq!(ids.len(), 1);
}

/// Runs `n` futures at once on the current runtime and returns their results.
pub(crate) async fn futures_join<F, Fut, T>(n: usize, make: F) -> Vec<T>
where
    F: Fn(usize) -> Fut,
    Fut: std::future::Future<Output = T>,
{
    let mut set = Vec::new();
    for i in 0..n {
        set.push(make(i));
    }
    let mut out = Vec::new();
    // Polled together so the requests genuinely overlap.
    let mut pending: Vec<std::pin::Pin<Box<dyn std::future::Future<Output = T> + '_>>> =
        set.into_iter().map(|f| Box::pin(f) as _).collect();
    while !pending.is_empty() {
        let (done, _, rest) = select_all(pending).await;
        out.push(done);
        pending = rest;
    }
    out
}

async fn select_all<'a, T>(
    futures: Vec<std::pin::Pin<Box<dyn std::future::Future<Output = T> + 'a>>>,
) -> (
    T,
    usize,
    Vec<std::pin::Pin<Box<dyn std::future::Future<Output = T> + 'a>>>,
) {
    use std::task::Poll;
    let mut futures = futures;
    std::future::poll_fn(move |cx| {
        for i in 0..futures.len() {
            if let Poll::Ready(value) = futures[i].as_mut().poll(cx) {
                drop(futures.swap_remove(i));
                return Poll::Ready((value, i, std::mem::take(&mut futures)));
            }
        }
        Poll::Pending
    })
    .await
}

pub(crate) async fn no_overspending_under_pressure(f: &Fixture) {
    let w = &f.world;
    // The student owes 7000 in all. Fourteen cashiers each take 1000 at the same moment.
    let thousand = pay(&f.student, 1000);
    let results = futures_join(14, |_| {
        w.post("/v1/fees/payments", &f.accountant, &thousand)
    })
    .await;
    let ok = results
        .iter()
        .filter(|r| r.status == StatusCode::CREATED)
        .count();
    let refused = results
        .iter()
        .filter(|r| r.status == StatusCode::BAD_REQUEST)
        .count();
    assert_eq!(
        (ok, refused),
        (7, 7),
        "{:?}",
        results
            .iter()
            .map(|r| (r.status, r.body["detail"].clone()))
            .collect::<Vec<_>>()
    );
    assert_eq!(
        w.count("select sum(amount) from fee_payment_line").await,
        7000,
        "exactly what was owed, no more"
    );
    assert_eq!(w.count("select count(*) from (select charge_id, sum(amount) s from fee_payment_line group by charge_id) t where s > 4000").await, 0);
    // Receipt numbers are 1..=7 with no gap and no repeat.
    let numbers: Vec<i32> =
        sqlx::query_scalar("select receipt_number from fee_payment order by receipt_number")
            .fetch_all(&w.owner)
            .await
            .unwrap();
    assert_eq!(numbers, (1..=7).collect::<Vec<_>>());
    assert_eq!(
        w.count("select count(*) from outbox_event where topic = 'payment.recorded'")
            .await,
        7
    );
    assert_eq!(
        w.count("select count(*) from outbox_event where topic = 'ledger.posted'")
            .await,
        7
    );
    assert_eq!(w.count("select count(*) from record_activity").await, 7);
    let _ = (&f.jan, &f.feb);
}

pub(crate) async fn all_or_nothing(f: &Fixture) {
    let w = &f.world;
    // The announcement cannot be written: the payment, its lines, the counter and the audit must go with it.
    sqlx::raw_sql("create function refuse_announcements() returns trigger language plpgsql as $$ begin raise exception 'outbox is down'; end $$;
                   create trigger refuse before insert on outbox_event for each row execute function refuse_announcements();")
        .execute(&w.owner).await.unwrap();
    let failed = w
        .post("/v1/fees/payments", &f.accountant, &pay(&f.student, 1000))
        .await;
    assert_eq!(
        (failed.status, failed.code()),
        (StatusCode::INTERNAL_SERVER_ERROR, "internal")
    );
    assert!(
        !failed.body.to_string().contains("outbox is down"),
        "the cause stays in the log, not in the answer"
    );
    assert!(failed.body["traceId"].as_str().is_some());
    for table in [
        "fee_payment",
        "fee_payment_line",
        "record_activity",
        "outbox_event",
        "fee_receipt_counter",
    ] {
        assert_eq!(
            w.count(&format!("select count(*) from {table}")).await,
            0,
            "{table}"
        );
    }
    sqlx::raw_sql("drop trigger refuse on outbox_event; drop function refuse_announcements();")
        .execute(&w.owner)
        .await
        .unwrap();
    let recovered = w
        .post("/v1/fees/payments", &f.accountant, &pay(&f.student, 1000))
        .await;
    assert_eq!(
        (
            recovered.status,
            recovered.body["receipt"]["receiptNumber"].clone()
        ),
        (StatusCode::CREATED, json!(1)),
        "no number was burnt by the failure"
    );
}
