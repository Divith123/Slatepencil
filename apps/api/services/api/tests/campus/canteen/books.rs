//! The books, the log, a failure that keeps nothing, and another institution.

use http::StatusCode;
use serde_json::json;

use super::{Fx, Put};

pub(crate) async fn the_books_and_the_log(f: &Fx) {
    let w = &f.world;
    let dal = f.dish("Dal rice", "lunch", 800, json!({})).await;
    f.fund(&f.asha, 5_000).await;
    w.post(
        "/v1/canteen/topups",
        &f.till,
        &json!({"studentId": f.ben, "amount": 700, "method": "card"}),
    )
    .await;
    f.order(&f.asha, &[(&dal, 2)], None).await;
    w.post(
        "/v1/wallets/adjustments",
        &f.accountant,
        &json!({"studentId": f.asha, "delta": -100, "reason": "Spilled"}),
    )
    .await;
    let today: String = sqlx::query_scalar("select (now() at time zone 'UTC')::date::text")
        .fetch_one(&f.world.owner)
        .await
        .unwrap();

    let books = w.get("/v1/wallets/reconciliation", &f.accountant).await;
    assert_eq!(books.status, StatusCode::OK);
    assert_eq!(books.body["day"], json!(today));
    let kinds: Vec<(&str, i64, i64)> = books.body["movements"]
        .as_array()
        .unwrap()
        .iter()
        .map(|m| {
            (
                m["kind"].as_str().unwrap(),
                m["count"].as_i64().unwrap(),
                m["amount"].as_i64().unwrap(),
            )
        })
        .collect();
    assert_eq!(
        kinds,
        [
            ("adjustment", 1, -100),
            ("purchase", 1, -1_600),
            ("topup", 2, 5_700)
        ]
    );
    let methods: Vec<(&str, i64, i64)> = books.body["topupsByMethod"]
        .as_array()
        .unwrap()
        .iter()
        .map(|m| {
            (
                m["method"].as_str().unwrap(),
                m["count"].as_i64().unwrap(),
                m["amount"].as_i64().unwrap(),
            )
        })
        .collect();
    assert_eq!(methods, [("card", 1, 700), ("cash", 1, 5_000)]);
    assert_eq!(
        (
            books.body["held"].clone(),
            books.body["wallets"].clone(),
            books.body["problems"].clone()
        ),
        (json!(3_300 + 700), json!(2), json!([]))
    );
    assert_eq!(
        w.get("/v1/wallets/reconciliation?day=2001-01-01", &f.accountant)
            .await
            .body["movements"],
        json!([])
    );
    assert_eq!(
        w.get("/v1/wallets/reconciliation?day=2026-13-45", &f.accountant)
            .await
            .status,
        StatusCode::BAD_REQUEST
    );
    // Today's takings leave out the orders that were refunded.
    let order = w.get("/v1/canteen/orders", &f.till).await.body["orders"][0]["id"]
        .as_str()
        .unwrap()
        .to_owned();
    assert_eq!(
        w.get("/v1/canteen/today", &f.till).await.body["takings"],
        1_600
    );
    w.post(
        &format!("/v1/wallets/orders/{order}/refund"),
        &f.accountant,
        &json!({"reason": "x"}),
    )
    .await;
    assert_eq!(w.get("/v1/canteen/today", &f.till).await.body["takings"], 0);
    f.books_agree().await;

    // The books notice what they should: a wallet holding money its ledger cannot explain...
    sqlx::query("update canteen_wallet set balance = balance + 5 where student_id = $1")
        .bind(&f.ben)
        .execute(&f.world.owner)
        .await
        .unwrap();
    let broken = w.get("/v1/wallets/reconciliation", &f.accountant).await;
    assert_eq!(
        broken.body["problems"],
        json!([{"kind": "wallet_total", "subject": "Asha Student2", "recorded": 705, "expected": 700}])
    );
    sqlx::query("update canteen_wallet set balance = balance - 5 where student_id = $1")
        .bind(&f.ben)
        .execute(&f.world.owner)
        .await
        .unwrap();
    // ... a charge that is not what the order cost, an order marked refunded with no refund behind it.
    sqlx::query("update canteen_order set total = total + 1")
        .execute(&f.world.owner)
        .await
        .unwrap();
    let kinds: Vec<String> = w
        .get("/v1/wallets/reconciliation", &f.accountant)
        .await
        .body["problems"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| p["kind"].as_str().unwrap().to_owned())
        .collect();
    assert_eq!(kinds, ["charge_mismatch", "refund_mismatch"]);
    sqlx::query("update canteen_order set total = total - 1")
        .execute(&f.world.owner)
        .await
        .unwrap();
    f.books_agree().await;

    // The log: newest first, by kind, paged, and only ever read.
    let log = w.get("/v1/wallets/log", &f.accountant).await;
    assert_eq!(log.body["events"][0]["kind"], "order.refunded");
    assert_eq!(
        log.body["events"][0]["summary"],
        "Order 1 for Asha Student1 was refunded. Reason: x"
    );
    assert_eq!(
        w.get("/v1/wallets/log?kind=nope", &f.accountant)
            .await
            .status,
        StatusCode::BAD_REQUEST
    );
    assert_eq!(
        w.get("/v1/wallets/log?limit=1&offset=1", &f.accountant)
            .await
            .body["events"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
    let _ = w.put("/v1/wallets/log", &f.accountant, &json!({})).await;
}

pub(crate) async fn a_failure_keeps_nothing(f: &Fx) {
    let w = &f.world;
    let dish = f.dish("Wrap", "lunch", 300, json!({"stock": 5})).await;
    f.fund(&f.asha, 3_000).await;
    let paid = f.order(&f.asha, &[(&dish, 2)], None).await;
    let order = paid.body["order"]["id"].as_str().unwrap().to_owned();
    assert_eq!(f.balance(&f.asha).await, 2_400);
    // A refund whose log line cannot be written is not half done.
    sqlx::raw_sql(
        "create function no_log() returns trigger language plpgsql as $$ begin raise exception 'forced'; end $$;
         create trigger no_log before insert on canteen_event for each row execute function no_log();",
    )
    .execute(&f.world.owner)
    .await
    .unwrap();
    let failed = w
        .post(
            &format!("/v1/wallets/orders/{order}/refund"),
            &f.accountant,
            &json!({"reason": "Wrong"}),
        )
        .await;
    assert_eq!(failed.status, StatusCode::INTERNAL_SERVER_ERROR);
    assert!(
        !failed.body.to_string().contains("forced"),
        "the database's words never reach the caller"
    );
    assert_eq!(f.balance(&f.asha).await, 2_400, "the money did not move");
    assert_eq!(
        f.world.count("select stock from canteen_item").await,
        3,
        "the stock did not move"
    );
    assert_eq!(
        f.world
            .count("select count(*) from canteen_order where status = 'paid'")
            .await,
        1
    );
    assert_eq!(f.lines("refund").await, 0);
    // A correction whose log line cannot be written changes no balance.
    let failed = w
        .post(
            "/v1/wallets/adjustments",
            &f.accountant,
            &json!({"studentId": f.asha, "delta": 100, "reason": "x"}),
        )
        .await;
    assert_eq!(failed.status, StatusCode::INTERNAL_SERVER_ERROR);
    assert_eq!(f.balance(&f.asha).await, 2_400);
    assert_eq!(f.lines("adjustment").await, 0);
    // A refused sale on diet whose log cannot be written still keeps nothing of the sale.
    w.put(
        &format!("/v1/diets/{}", f.asha),
        &f.admin,
        &json!({"allergens": ["milk"], "diets": []}),
    )
    .await;
    sqlx::query("drop trigger no_log on canteen_event")
        .execute(&f.world.owner)
        .await
        .unwrap();
    w.put(
        &format!("/v1/diets/{}", f.asha),
        &f.admin,
        &json!({"allergens": ["milk"], "diets": []}),
    )
    .await;
    let milky = f
        .dish("Milk shake", "snack", 100, json!({"allergens": ["milk"]}))
        .await;
    sqlx::query("create trigger no_log before insert on canteen_event for each row execute function no_log()").execute(&f.world.owner).await.unwrap();
    let blocked = f.order(&f.asha, &[(&milky, 1)], None).await;
    assert_eq!(
        blocked.status,
        StatusCode::INTERNAL_SERVER_ERROR,
        "the log is part of the answer"
    );
    assert_eq!(f.world.count("select count(*) from canteen_order").await, 1);
    sqlx::query("drop trigger no_log on canteen_event")
        .execute(&f.world.owner)
        .await
        .unwrap();
    // A top-up whose ledger line cannot be written (a trigger of our own) moves no money.
    sqlx::raw_sql(
        "create function no_topup() returns trigger language plpgsql as $$ begin if new.kind = 'topup' then raise exception 'forced'; end if; return new; end $$;
         create trigger no_topup before insert on canteen_ledger for each row execute function no_topup();",
    )
    .execute(&f.world.owner)
    .await
    .unwrap();
    let failed = w.post("/v1/canteen/topups", &f.till, &json!({"studentId": f.asha, "amount": 500, "method": "cash", "clientRequestId": "forced-key-0001"})).await;
    assert_eq!(failed.status, StatusCode::INTERNAL_SERVER_ERROR);
    assert_eq!(f.balance(&f.asha).await, 2_400);
    assert_eq!(
        f.world.count("select count(*) from idempotency_key").await,
        0
    );
    // The ledger itself is never changed: the trigger of the fixture would have said so.
    let tamper = sqlx::query("update canteen_ledger set note = 'x'")
        .execute(&f.world.owner)
        .await;
    assert!(tamper.is_err());
}

pub(crate) async fn another_institution(f: &Fx) {
    let w = &f.world;
    let dish = f.dish("Wrap", "lunch", 300, json!({})).await;
    f.fund(&f.asha, 1_000).await;
    let paid = f.order(&f.asha, &[(&dish, 1)], None).await;
    let order = paid.body["order"]["id"].as_str().unwrap().to_owned();
    // B's owner sees nothing of A's, and cannot reach it by id.
    assert_eq!(
        w.get("/v1/canteen/orders", &f.owner_b).await.body["total"],
        0
    );
    assert_eq!(
        w.get("/v1/canteen/wallets", &f.owner_b).await.body["total"],
        0
    );
    assert_eq!(
        w.get("/v1/canteen/ledger", &f.owner_b).await.body["total"],
        0
    );
    assert_eq!(w.get("/v1/wallets/log", &f.owner_b).await.body["total"], 0);
    assert_eq!(
        w.get("/v1/canteen/menu", &f.owner_b).await.body["items"],
        json!([])
    );
    assert_eq!(
        w.post(
            &format!("/v1/wallets/orders/{order}/refund"),
            &f.owner_b,
            &json!({"reason": "x"})
        )
        .await
        .status,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        w.post(
            "/v1/canteen/topups",
            &f.owner_b,
            &json!({"studentId": f.asha, "amount": 5, "method": "cash"})
        )
        .await
        .status,
        StatusCode::NOT_FOUND
    );
    // The application isolates on its own: the same holds when the database does not.
    let alone = w.without_rls();
    assert_eq!(
        alone.get("/v1/canteen/orders", &f.owner_b).await.body["total"],
        0
    );
    assert_eq!(
        alone
            .post(
                &format!("/v1/wallets/orders/{order}/refund"),
                &f.owner_b,
                &json!({"reason": "x"})
            )
            .await
            .status,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        alone
            .post(
                "/v1/canteen/orders",
                &f.owner_b,
                &json!({"studentId": f.asha, "lines": [{"itemId": dish, "qty": 1}]})
            )
            .await
            .status,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        alone.get("/v1/diets?q=student1", &f.owner_b).await.body["total"],
        0
    );
    // And the wallets of A are untouched.
    assert_eq!(f.balance(&f.asha).await, 700);
}
