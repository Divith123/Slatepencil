//! Money in and out of a wallet: top-ups, refunds, corrections and limits, as in
//! `canteen-books.e2e-spec.ts`.

use http::StatusCode;
use serde_json::json;

use super::{Fx, Put};

pub(crate) async fn topups(f: &Fx) {
    let w = &f.world;
    let top =
        |body: serde_json::Value| async move { w.post("/v1/canteen/topups", &f.till, &body).await };
    let made = top(json!({"studentId": f.asha, "amount": 2_500, "method": "bank-transfer", "reference": " REF-1 ", "note": "term fees"})).await;
    assert_eq!(made.status, StatusCode::CREATED, "{}", made.body);
    assert_eq!(made.body["balance"], 2_500);
    let entry = &made.body["entry"];
    assert_eq!(
        (
            entry["kind"].clone(),
            entry["delta"].clone(),
            entry["balanceAfter"].clone(),
            entry["method"].clone(),
            entry["reference"].clone(),
            entry["studentName"].clone(),
            entry["orderNumber"].clone()
        ),
        (
            json!("topup"),
            json!(2_500),
            json!(2_500),
            json!("bank-transfer"),
            json!("REF-1"),
            json!("Asha Student1"),
            json!(null)
        )
    );
    assert_eq!(f.balance(&f.asha).await, 2_500);

    // The same request id is the same top-up, answered from the first (200 with a header).
    let key = "topup-key-0001";
    let first =
        top(json!({"studentId": f.ben, "amount": 700, "method": "cash", "clientRequestId": key}))
            .await;
    assert_eq!(first.status, StatusCode::CREATED);
    let again =
        top(json!({"studentId": f.ben, "amount": 700, "method": "cash", "clientRequestId": key}))
            .await;
    assert_eq!(again.status, StatusCode::OK, "{}", again.body);
    assert_eq!(
        again
            .headers
            .get("idempotent-replay")
            .map(|v| v.to_str().unwrap()),
        Some("true")
    );
    assert_eq!(again.body["entry"]["id"], first.body["entry"]["id"]);
    assert_eq!(f.balance(&f.ben).await, 700);
    // Another amount, method or student under the same id is refused, not replayed.
    for body in [
        json!({"studentId": f.ben, "amount": 800, "method": "cash", "clientRequestId": key}),
        json!({"studentId": f.ben, "amount": 700, "method": "card", "clientRequestId": key}),
        json!({"studentId": f.asha, "amount": 700, "method": "cash", "clientRequestId": key}),
    ] {
        let reply = top(body.clone()).await;
        assert_eq!(
            (reply.status, reply.code()),
            (StatusCode::CONFLICT, "idempotency-key-reused"),
            "{body}"
        );
        assert_eq!(
            reply.body["detail"],
            "That request id was used for another top-up."
        );
    }
    assert_eq!(f.lines("topup").await, 2);

    // Many at once lose none of them.
    let burst = super::support::join_all(8, |i| top(json!({"studentId": f.asha, "amount": 100 + i64::try_from(i).unwrap(), "method": "cash"}))).await;
    assert!(burst.iter().all(|r| r.status == StatusCode::CREATED));
    assert_eq!(f.balance(&f.asha).await, 2_500 + 800 + 28);
    f.books_agree().await;

    // A wallet is kept to what it can hold; the cap is in the data too.
    for _ in 0..9 {
        assert_eq!(
            top(json!({"studentId": f.ben, "amount": 100_000_000, "method": "cash"}))
                .await
                .status,
            StatusCode::CREATED
        );
    }
    assert_eq!(
        top(json!({"studentId": f.ben, "amount": 99_999_300, "method": "cash"}))
            .await
            .status,
        StatusCode::CREATED
    );
    let over = top(json!({"studentId": f.ben, "amount": 1, "method": "cash"})).await;
    assert_eq!(
        (over.status, over.code()),
        (StatusCode::CONFLICT, "wallet-bounds")
    );
    assert_eq!(
        over.body["detail"],
        "That would take the wallet below nothing or over what it can hold."
    );
    // Someone in another institution, or who does not exist.
    for student in [f.other.as_str(), "3f2c1a9e-0000-4000-8000-0000000000dd"] {
        let reply = top(json!({"studentId": student, "amount": 100, "method": "cash"})).await;
        assert_eq!(reply.status, StatusCode::NOT_FOUND, "{student}");
    }
    for (body, message) in [
        (
            json!({"studentId": f.asha, "amount": 0, "method": "cash"}),
            "Give an amount above nothing.",
        ),
        (
            json!({"studentId": f.asha, "amount": 100_000_001, "method": "cash"}),
            "That is more than one top-up may be.",
        ),
        (
            json!({"studentId": f.asha, "amount": 1.5, "method": "cash"}),
            "Give the amount in whole minor units.",
        ),
        (
            json!({"studentId": f.asha, "amount": 5, "method": "cheque"}),
            "Say how it was paid.",
        ),
        (
            json!({"studentId": f.asha, "amount": 5, "method": "cash", "reference": "x".repeat(61)}),
            "reference must be shorter than or equal to 60 characters",
        ),
    ] {
        let reply = top(body.clone()).await;
        assert_eq!(
            (reply.status, reply.body["detail"].as_str()),
            (StatusCode::BAD_REQUEST, Some(message)),
            "{body}"
        );
    }
    // The wallets in use, by name, with what they hold; the ledger by student, day and kind.
    let wallets = w.get("/v1/canteen/wallets?q=student2", &f.accountant).await;
    assert_eq!(
        (
            wallets.body["total"].clone(),
            wallets.body["wallets"][0]["balance"].clone()
        ),
        (json!(1), json!(1_000_000_000_i64))
    );
    let all = w.get("/v1/canteen/wallets", &f.accountant).await;
    assert_eq!(all.body["total"], 2);
    assert_eq!(all.body["held"], 1_000_000_000_i64 + 3_328);
    let ledger = w
        .get(
            &format!("/v1/canteen/ledger?studentId={}&kind=topup", f.asha),
            &f.accountant,
        )
        .await;
    assert_eq!(ledger.body["total"], 9);
    let today: String = sqlx::query_scalar("select (now() at time zone 'UTC')::date::text")
        .fetch_one(&f.world.owner)
        .await
        .unwrap();
    assert_eq!(
        w.get(
            &format!("/v1/canteen/ledger?day={today}&limit=2"),
            &f.accountant
        )
        .await
        .body["entries"]
            .as_array()
            .unwrap()
            .len(),
        2
    );
    assert_eq!(
        w.get("/v1/canteen/ledger?day=2001-01-01", &f.accountant)
            .await
            .body["total"],
        0
    );
    f.books_agree().await;
}

pub(crate) async fn refunds(f: &Fx) {
    let w = &f.world;
    let dal = f.dish("Dal rice", "lunch", 800, json!({"stock": 10})).await;
    let tea = f.dish("Tea", "snack", 150, json!({"stock": 4})).await;
    f.fund(&f.asha, 10_000).await;
    w.put(
        &format!("/v1/wallets/{}/limit", f.asha),
        &f.accountant,
        &json!({"limit": 1_000}),
    )
    .await;
    let paid = f.order(&f.asha, &[(&dal, 1)], None).await;
    let id = paid.body["order"]["id"].as_str().unwrap().to_owned();
    assert_eq!(
        f.order(&f.asha, &[(&dal, 1)], None).await.body["reason"],
        "limit"
    );
    let refund = |id: String, body: serde_json::Value| async move {
        w.post(
            &format!("/v1/wallets/orders/{id}/refund"),
            &f.accountant,
            &body,
        )
        .await
    };

    // A reason is wanted.
    for body in [
        json!({}),
        json!({"reason": "  "}),
        json!({"reason": "x".repeat(201)}),
        json!({"reason": "ok", "restock": "yes"}),
    ] {
        let reply = refund(id.clone(), body.clone()).await;
        assert_eq!(reply.status, StatusCode::BAD_REQUEST, "{body}");
    }
    assert_eq!(
        refund(id.clone(), json!({})).await.body["detail"],
        "Say why, so the record shows the reason."
    );
    let done = refund(id.clone(), json!({"reason": "  Wrong dish  "})).await;
    assert_eq!(done.status, StatusCode::OK, "{}", done.body);
    assert_eq!(
        (
            done.body["status"].clone(),
            done.body["refundReason"].clone(),
            done.body["refundedByName"].clone()
        ),
        (
            json!("refunded"),
            json!("Wrong dish"),
            json!("Person accountant")
        )
    );
    assert!(done.body["refundedAt"].as_str().unwrap().ends_with('Z'));
    assert_eq!(f.balance(&f.asha).await, 10_000);
    assert_eq!(
        f.world
            .count("select stock from canteen_item where name = 'Dal rice'")
            .await,
        10,
        "portions back on the shelf"
    );
    // The refund freed the day's limit.
    assert_eq!(
        f.order(&f.asha, &[(&dal, 1)], None).await.body["outcome"],
        "paid"
    );
    // Refunded once, however many press the button.
    let again = refund(id.clone(), json!({"reason": "again"})).await;
    assert_eq!(
        (again.status, again.code()),
        (StatusCode::CONFLICT, "already-refunded")
    );
    let second = f.order(&f.ben, &[(&tea, 1)], None).await;
    assert_eq!(second.body["reason"], "short");
    f.fund(&f.ben, 1_000).await;
    let tea_order = f.order(&f.ben, &[(&tea, 2)], None).await.body["order"]["id"]
        .as_str()
        .unwrap()
        .to_owned();
    let clicks = super::support::join_all(6, |_| {
        refund(
            tea_order.clone(),
            json!({"reason": "twice", "restock": false}),
        )
    })
    .await;
    assert_eq!(
        clicks.iter().filter(|r| r.status == StatusCode::OK).count(),
        1
    );
    assert_eq!(
        clicks
            .iter()
            .filter(|r| r.status == StatusCode::CONFLICT)
            .count(),
        5
    );
    assert_eq!(f.balance(&f.ben).await, 1_000, "the money came back once");
    assert_eq!(
        f.world
            .count("select stock from canteen_item where name = 'Tea'")
            .await,
        2,
        "served food is not put back"
    );
    assert_eq!(f.lines("refund").await, 2);
    // An order that cost nothing writes no money line.
    sqlx::query("insert into canteen_order (id, workspace_id, number, student_id, student_name, day, at, total) values ('3f2c1a9e-0000-4000-8000-0000000000f1', 'w-aaaaaaaa', 99, $1, 'Asha Student1', now()::date, now(), 0)")
        .bind(&f.asha).execute(&f.world.owner).await.unwrap();
    let free = refund(
        "3f2c1a9e-0000-4000-8000-0000000000f1".into(),
        json!({"reason": "free"}),
    )
    .await;
    assert_eq!(free.status, StatusCode::OK, "{}", free.body);
    assert_eq!(f.lines("refund").await, 2);
    // Another institution's order, one that does not exist, and an address that is no id.
    for target in ["3f2c1a9e-0000-4000-8000-0000000000aa", "nope"] {
        assert_eq!(
            refund(target.into(), json!({"reason": "x"})).await.status,
            StatusCode::NOT_FOUND,
            "{target}"
        );
    }
    let theirs = w
        .post(
            &format!("/v1/wallets/orders/{id}/refund"),
            &f.owner_b,
            &json!({"reason": "x"}),
        )
        .await;
    assert_eq!(theirs.status, StatusCode::NOT_FOUND);
    f.books_agree().await;
}

pub(crate) async fn corrections_and_limits(f: &Fx) {
    let w = &f.world;
    f.fund(&f.asha, 1_000).await;
    let adjust = |body: serde_json::Value| async move {
        w.post("/v1/wallets/adjustments", &f.accountant, &body)
            .await
    };
    let credit = adjust(json!({"studentId": f.asha, "delta": 250, "reason": "  Goodwill  "})).await;
    assert_eq!(
        (credit.status, credit.body["balance"].clone()),
        (StatusCode::CREATED, json!(1_250))
    );
    let debit = adjust(json!({"studentId": f.asha, "delta": -300, "reason": "Spilled"})).await;
    assert_eq!(debit.body["balance"], 950);
    let lines = w
        .get("/v1/canteen/ledger?kind=adjustment", &f.accountant)
        .await;
    assert_eq!(
        (
            lines.body["entries"][0]["note"].clone(),
            lines.body["entries"][1]["note"].clone()
        ),
        (json!("Spilled"), json!("Goodwill"))
    );
    let log = w
        .get("/v1/wallets/log?kind=wallet.adjusted", &f.accountant)
        .await;
    assert_eq!(
        log.body["events"][0]["summary"],
        "The wallet of Asha Student1 was debited. Reason: Spilled"
    );
    assert!(
        !log.body.to_string().contains("950"),
        "no balance in the log"
    );
    // More than is there, more than fits, and nothing.
    let more = adjust(json!({"studentId": f.asha, "delta": -951, "reason": "x"})).await;
    assert_eq!(
        (more.status, more.body["detail"].as_str()),
        (
            StatusCode::CONFLICT,
            Some("The wallet does not hold that much to take out.")
        )
    );
    for _ in 0..10 {
        adjust(json!({"studentId": f.asha, "delta": 100_000_000, "reason": "fill"})).await;
    }
    let fits = adjust(json!({"studentId": f.asha, "delta": 100_000_000, "reason": "x"})).await;
    assert_eq!(
        (fits.status, fits.body["detail"].as_str()),
        (
            StatusCode::CONFLICT,
            Some("That would put the wallet over what it can hold.")
        )
    );
    let nothing = adjust(json!({"studentId": f.asha, "delta": 0, "reason": "x"})).await;
    assert_eq!(
        (nothing.status, nothing.body["detail"].as_str()),
        (
            StatusCode::BAD_REQUEST,
            Some("Give an amount other than nothing.")
        )
    );
    assert_eq!(
        adjust(json!({"studentId": f.asha, "delta": 100_000_001, "reason": "x"}))
            .await
            .body["detail"],
        "That is more than one correction may be."
    );
    assert_eq!(
        adjust(json!({"studentId": f.asha, "delta": 5})).await.body["detail"],
        "Say why, so the record shows the reason."
    );
    assert_eq!(
        adjust(json!({"studentId": f.other, "delta": 5, "reason": "x"}))
            .await
            .status,
        StatusCode::NOT_FOUND
    );
    // A limit is set, logged, and taken away again.
    let path = format!("/v1/wallets/{}/limit", f.asha);
    assert_eq!(
        w.put(&path, &f.accountant, &json!({"limit": 500}))
            .await
            .body["dailyLimit"],
        500
    );
    assert_eq!(
        w.get("/v1/canteen/pupils?q=asha", &f.till).await.body["pupils"][0]["dailyLimit"],
        500
    );
    assert_eq!(
        w.put(&path, &f.accountant, &json!({"limit": null}))
            .await
            .body["dailyLimit"],
        json!(null)
    );
    let log = w
        .get("/v1/wallets/log?kind=wallet.limit", &f.accountant)
        .await;
    assert_eq!(
        log.body["events"][0]["summary"],
        "The daily limit of Asha Student1 was removed."
    );
    assert_eq!(
        log.body["events"][1]["summary"],
        "A daily limit was set for Asha Student1."
    );
    for (body, message) in [
        (
            json!({"limit": 0}),
            "A limit must be above nothing; clear it to remove the limit.",
        ),
        (
            json!({"limit": 1.5}),
            "Give the limit in whole minor units.",
        ),
        (
            json!({"limit": 100_000_001}),
            "limit must not be greater than 100000000",
        ),
    ] {
        let reply = w.put(&path, &f.accountant, &body).await;
        assert_eq!(
            (reply.status, reply.body["detail"].as_str()),
            (StatusCode::BAD_REQUEST, Some(message)),
            "{body}"
        );
    }
    assert_eq!(
        w.put(
            &format!("/v1/wallets/{}/limit", f.other),
            &f.accountant,
            &json!({"limit": 5})
        )
        .await
        .status,
        StatusCode::NOT_FOUND
    );
    f.books_agree().await;
}
