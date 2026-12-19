//! Many requests at once. The database is made to fight itself: the invariant is asserted, never
//! who wins.

use http::StatusCode;
use serde_json::json;

use super::Fx;

pub(crate) async fn many_orders_on_one_wallet(f: &Fx) {
    let w = &f.world;
    let dish = f.dish("Wrap", "lunch", 300, json!({})).await;
    f.fund(&f.asha, 1_000).await;
    // Slow the charge down so the orders really overlap.
    sqlx::raw_sql(
        "create function slow_ledger() returns trigger language plpgsql as $$ begin perform pg_sleep(0.05); return new; end $$;
         create trigger slow_ledger before insert on canteen_ledger for each row execute function slow_ledger();",
    )
    .execute(&f.world.owner)
    .await
    .unwrap();
    let replies = super::support::join_all(10, |_| f.order(&f.asha, &[(&dish, 1)], None)).await;
    let paid = replies
        .iter()
        .filter(|r| r.body["outcome"] == "paid")
        .count();
    let short = replies
        .iter()
        .filter(|r| r.body["reason"] == "short")
        .count();
    assert_eq!(
        (paid, short),
        (3, 7),
        "{:?}",
        replies
            .iter()
            .map(|r| r.body.to_string())
            .collect::<Vec<_>>()
    );
    assert_eq!(
        f.balance(&f.asha).await,
        100,
        "the same money is never spent twice"
    );
    f.books_agree().await;

    // A daily limit holds even when the orders race.
    f.fund(&f.ben, 10_000).await;
    w.put_limit(&f.ben, &f.accountant, 600).await;
    let limited = super::support::join_all(8, |_| f.order(&f.ben, &[(&dish, 1)], None)).await;
    assert_eq!(
        limited
            .iter()
            .filter(|r| r.body["outcome"] == "paid")
            .count(),
        2,
        "{:?}",
        limited
            .iter()
            .map(|r| r.body.to_string())
            .collect::<Vec<_>>()
    );
    assert_eq!(
        limited
            .iter()
            .filter(|r| r.body["reason"] == "limit")
            .count(),
        6
    );

    // Money moving in and out of one wallet at once stays honest.
    let before = f.balance(&f.asha).await;
    let dish = &dish;
    let calls = super::support::join_all(12, |i| async move {
        match i % 3 {
            0 => {
                w.post(
                    "/v1/canteen/topups",
                    &f.till,
                    &json!({"studentId": f.asha, "amount": 500, "method": "cash"}),
                )
                .await
            }
            1 => {
                w.post(
                    "/v1/wallets/adjustments",
                    &f.accountant,
                    &json!({"studentId": f.asha, "delta": -40, "reason": "Spilled"}),
                )
                .await
            }
            _ => f.order(&f.asha, &[(dish, 1)], None).await,
        }
    })
    .await;
    assert!(
        calls
            .iter()
            .all(|r| r.status.is_success() || r.status == StatusCode::CONFLICT),
        "{:?}",
        calls
            .iter()
            .map(|r| (r.status, r.body.to_string()))
            .collect::<Vec<_>>()
    );
    let topped = calls
        .iter()
        .filter(|r| r.body.get("entry").is_some_and(|e| e["kind"] == "topup"))
        .count();
    let adjusted = calls
        .iter()
        .filter(|r| {
            r.status == StatusCode::CREATED
                && r.body.get("balance").is_some()
                && r.body.get("entry").is_none()
        })
        .count();
    let sold = calls.iter().filter(|r| r.body["outcome"] == "paid").count();
    let expected = before + 500 * i64::try_from(topped).unwrap()
        - 40 * i64::try_from(adjusted).unwrap()
        - 300 * i64::try_from(sold).unwrap();
    assert_eq!(f.balance(&f.asha).await, expected);
    f.books_agree().await;
}

trait Limit {
    async fn put_limit(&self, student: &str, cookie: &str, limit: i64);
}

impl Limit for super::World {
    async fn put_limit(&self, student: &str, cookie: &str, limit: i64) {
        use super::Put;
        let reply = self
            .put(
                &format!("/v1/wallets/{student}/limit"),
                cookie,
                &json!({"limit": limit}),
            )
            .await;
        assert_eq!(reply.status, StatusCode::OK);
    }
}

pub(crate) async fn portions_and_numbers(f: &Fx) {
    let counted = f.dish("Wrap", "lunch", 100, json!({"stock": 3})).await;
    let other = f.dish("Roll", "lunch", 100, json!({"stock": 50})).await;
    // Enough students for the orders to come from different wallets.
    let mut students = vec![f.asha.clone(), f.ben.clone()];
    for n in 10..20 {
        students.push(f.world.student(super::A, n).await);
    }
    for s in &students {
        f.fund(s, 10_000).await;
    }
    sqlx::raw_sql(
        "create function slow_stock() returns trigger language plpgsql as $$ begin perform pg_sleep(0.05); return new; end $$;
         create trigger slow_stock before update on canteen_item for each row execute function slow_stock();",
    )
    .execute(&f.world.owner)
    .await
    .unwrap();
    // Exactly as many orders get through as there are portions.
    let tries = super::support::join_all(students.len(), |i| {
        f.order(&students[i], &[(&counted, 1)], None)
    })
    .await;
    let sold = tries.iter().filter(|r| r.body["outcome"] == "paid").count();
    let out = tries.iter().filter(|r| r.body["reason"] == "stock").count();
    assert_eq!(
        (sold, out),
        (3, students.len() - 3),
        "{:?}",
        tries.iter().map(|r| r.body.to_string()).collect::<Vec<_>>()
    );
    assert_eq!(
        f.world
            .count("select stock from canteen_item where name = 'Wrap'")
            .await,
        0
    );
    let ran_out = tries.iter().find(|r| r.body["reason"] == "stock").unwrap();
    assert_eq!(ran_out.body["message"], "Wrap has run out.");
    // Orders for the same dishes in opposite orders do not wait on each other.
    let both = super::support::join_all(students.len(), |i| {
        let lines = if i % 2 == 0 {
            [(&counted, 0), (&other, 1)]
        } else {
            [(&other, 1), (&counted, 0)]
        };
        let student = students[i].clone();
        async move {
            f.order(&student, &[(lines[0].0, 1), (lines[1].0, 1)], None)
                .await
        }
    })
    .await;
    assert!(
        both.iter().all(|r| r.status == StatusCode::OK),
        "{:?}",
        both.iter()
            .map(|r| (r.status, r.body.to_string()))
            .collect::<Vec<_>>()
    );
    // Order numbers have no gaps and no repeats however many are taken at once.
    let numbers: i64 = f
        .world
        .count("select count(distinct number) from canteen_order")
        .await;
    let max: i64 = f.world.count("select max(number) from canteen_order").await;
    let total: i64 = f.world.count("select count(*) from canteen_order").await;
    assert_eq!(
        (numbers, max),
        (total, total),
        "numbers are 1..n, each once"
    );
    // A dish whose portions are not counted is left alone.
    let free = f.dish("Water", "snack", 0, json!({})).await;
    let reply = f.order(&f.asha, &[(&free, 3)], None).await;
    assert_eq!(
        (
            reply.body["outcome"].clone(),
            reply.body["order"]["total"].clone()
        ),
        (json!("paid"), json!(0))
    );
    assert_eq!(
        f.world
            .count("select count(*) from canteen_item where stock is null and name = 'Water'")
            .await,
        1
    );
    f.books_agree().await;
}

pub(crate) async fn one_refund_for_many_clicks(f: &Fx) {
    let dish = f.dish("Wrap", "lunch", 300, json!({"stock": 20})).await;
    f.fund(&f.asha, 10_000).await;
    let mut ids = Vec::new();
    for _ in 0..4 {
        ids.push(
            f.order(&f.asha, &[(&dish, 1)], None).await.body["order"]["id"]
                .as_str()
                .unwrap()
                .to_owned(),
        );
    }
    sqlx::raw_sql(
        "create function slow_refund() returns trigger language plpgsql as $$ begin perform pg_sleep(0.05); return new; end $$;
         create trigger slow_refund before update on canteen_order for each row execute function slow_refund();",
    )
    .execute(&f.world.owner)
    .await
    .unwrap();
    // Each order is given back once however many presses; different orders refund independently.
    let presses = super::support::join_all(ids.len() * 3, |i| {
        let id = ids[i % ids.len()].clone();
        async move {
            f.world
                .post(
                    &format!("/v1/wallets/orders/{id}/refund"),
                    &f.accountant,
                    &json!({"reason": "Wrong"}),
                )
                .await
        }
    })
    .await;
    assert_eq!(
        presses
            .iter()
            .filter(|r| r.status == StatusCode::OK)
            .count(),
        4
    );
    assert_eq!(
        presses
            .iter()
            .filter(|r| r.status == StatusCode::CONFLICT)
            .count(),
        8
    );
    assert_eq!(f.balance(&f.asha).await, 10_000);
    assert_eq!(
        f.world
            .count("select stock from canteen_item where name = 'Wrap'")
            .await,
        20
    );
    f.books_agree().await;
}
