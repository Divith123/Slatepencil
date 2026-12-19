//! The counter: taking an order and the refusals, as in `canteen-counter.e2e-spec.ts`.

use http::StatusCode;
use serde_json::json;

use super::{Fx, Put};

pub(crate) async fn taking_an_order(f: &Fx) {
    let w = &f.world;
    let dal = f.dish("Dal rice", "lunch", 800, json!({})).await;
    let tea = f.dish("Tea", "snack", 150, json!({})).await;
    f.fund(&f.asha, 10_000).await;

    let paid = f.order(&f.asha, &[(&dal, 2), (&tea, 1)], None).await;
    assert_eq!(paid.status, StatusCode::OK, "{}", paid.body);
    assert_eq!(paid.body["outcome"], "paid");
    assert_eq!(paid.body["balance"], 10_000 - 1_750);
    let order = &paid.body["order"];
    assert_eq!(
        (
            order["number"].clone(),
            order["total"].clone(),
            order["status"].clone(),
            order["studentName"].clone(),
            order["admissionNumber"].clone(),
            order["className"].clone()
        ),
        (
            json!(1),
            json!(1_750),
            json!("paid"),
            json!("Asha Student1"),
            json!("A-1"),
            json!("Class 5")
        )
    );
    assert_eq!(
        order["lines"],
        json!([
            {"itemId": dal, "name": "Dal rice", "slot": "lunch", "unitPrice": 800, "qty": 2, "coveredQty": 0, "lineTotal": 1_600},
            {"itemId": tea, "name": "Tea", "slot": "snack", "unitPrice": 150, "qty": 1, "coveredQty": 0, "lineTotal": 150}
        ])
    );
    assert!(order["at"].as_str().unwrap().ends_with('Z'));
    assert_eq!(f.balance(&f.asha).await, 8_250);
    let charge = w
        .get("/v1/canteen/ledger?kind=purchase", &f.accountant)
        .await;
    assert_eq!(
        (
            charge.body["entries"][0]["delta"].clone(),
            charge.body["entries"][0]["balanceAfter"].clone(),
            charge.body["entries"][0]["orderNumber"].clone()
        ),
        (json!(-1_750), json!(8_250), json!(1))
    );
    // The second order is number 2.
    let second = f.order(&f.asha, &[(&tea, 1)], None).await;
    assert_eq!(second.body["order"]["number"], 2);

    // The sold price and name stay as sold when the dish changes.
    let changed = w
        .put(&format!("/v1/menus/items/{dal}"), &f.admin, &json!({"name": "Dal deluxe", "slot": "lunch", "price": 2_000, "allergens": [], "diets": [], "checked": true, "planMeal": false, "available": true}))
        .await;
    assert_eq!(changed.status, StatusCode::OK);
    let read = w.get("/v1/canteen/orders", &f.till).await;
    assert_eq!(read.body["total"], 2);
    let first = read.body["orders"]
        .as_array()
        .unwrap()
        .iter()
        .find(|o| o["number"] == 1)
        .unwrap();
    assert_eq!(
        (
            first["lines"][0]["name"].clone(),
            first["lines"][0]["unitPrice"].clone()
        ),
        (json!("Dal rice"), json!(800))
    );

    // The day's figures: orders, takings, refusals, top-ups; the latest orders, newest first.
    let today = w.get("/v1/canteen/today", &f.till).await;
    assert_eq!(
        (
            today.body["orders"].clone(),
            today.body["takings"].clone(),
            today.body["blocked"].clone(),
            today.body["topups"].clone(),
            today.body["recent"][0]["number"].clone()
        ),
        (json!(2), json!(1_900), json!(0), json!(10_000), json!(2))
    );
    // Filters and paging.
    assert_eq!(
        w.get(&format!("/v1/canteen/orders?studentId={}", f.ben), &f.till)
            .await
            .body["total"],
        0
    );
    assert_eq!(
        w.get("/v1/canteen/orders?status=refunded", &f.till)
            .await
            .body["total"],
        0
    );
    assert_eq!(
        w.get("/v1/canteen/orders?limit=1&offset=1", &f.till)
            .await
            .body["orders"][0]["number"],
        1
    );
    assert_eq!(
        w.get("/v1/canteen/orders?day=2001-01-01", &f.till)
            .await
            .body["total"],
        0
    );
    let bad_day = w.get("/v1/canteen/orders?day=2026-13-45", &f.till).await;
    assert_eq!(
        (bad_day.status, bad_day.body["detail"].as_str()),
        (
            StatusCode::BAD_REQUEST,
            Some("Use a date written as YYYY-MM-DD.")
        ),
        "the legacy answered a 500"
    );
    assert_eq!(
        w.get("/v1/canteen/orders?status=nope", &f.till)
            .await
            .status,
        StatusCode::BAD_REQUEST
    );

    // An order that takes the wallet to exactly nothing is paid.
    f.fund(&f.ben, 800).await;
    let exact = f.order(&f.ben, &[(&tea, 1), (&tea, 0)], None).await;
    assert_eq!(exact.body["detail"], "Order at least one.");
    let lunch = f.dish("Wrap", "lunch", 800, json!({})).await;
    let exact = f.order(&f.ben, &[(&lunch, 1)], None).await;
    assert_eq!(
        (exact.body["outcome"].clone(), exact.body["balance"].clone()),
        (json!("paid"), json!(0))
    );
    f.books_agree().await;

    // The counter's lookup: a few letters, a handful, the wallet and what they must not eat.
    let pupils = w.get("/v1/canteen/pupils?q=asha", &f.till).await;
    assert_eq!(pupils.status, StatusCode::OK);
    let asha = &pupils.body["pupils"][0];
    assert_eq!(
        (
            asha["name"].clone(),
            asha["balance"].clone(),
            asha["spentToday"].clone(),
            asha["className"].clone(),
            asha["dailyLimit"].clone(),
            asha["coveredToday"].clone()
        ),
        (
            json!("Asha Student1"),
            json!(8_100),
            json!(1_900),
            json!("Class 5"),
            json!(null),
            json!([])
        )
    );
    assert_eq!(
        w.get("/v1/canteen/pupils?q=a", &f.till).await.body["pupils"],
        json!([]),
        "one letter is no search"
    );
    assert_eq!(
        w.get("/v1/canteen/pupils", &f.till).await.body["pupils"],
        json!([])
    );
    let theirs = w.get("/v1/canteen/pupils?q=student", &f.owner_b).await;
    assert_eq!(
        theirs.body["pupils"].as_array().unwrap().len(),
        1,
        "only the institution's own students"
    );
    assert_eq!(theirs.body["pupils"][0]["studentId"], json!(f.other));
}

pub(crate) async fn declined_and_refused(f: &Fx) {
    let w = &f.world;
    let dal = f.dish("Dal rice", "lunch", 800, json!({})).await;
    let counted = f.dish("Wrap", "lunch", 900, json!({"stock": 3})).await;
    f.fund(&f.asha, 500).await;

    // The wallet cannot pay; nothing of the order is kept, not even the stock.
    let short = f.order(&f.asha, &[(&counted, 2), (&dal, 1)], None).await;
    assert_eq!(short.status, StatusCode::OK);
    assert_eq!(
        (
            short.body["outcome"].clone(),
            short.body["reason"].clone(),
            short.body["order"].clone(),
            short.body["amount"].clone()
        ),
        (
            json!("declined"),
            json!("short"),
            json!(null),
            json!(2_600 - 500)
        )
    );
    assert_eq!(
        short.body["message"],
        "The wallet does not hold enough for this order."
    );
    assert_eq!(f.world.count("select count(*) from canteen_order").await, 0);
    assert_eq!(
        f.world
            .count("select stock from canteen_item where name = 'Wrap'")
            .await,
        3
    );
    assert_eq!(f.lines("purchase").await, 0);
    assert_eq!(f.balance(&f.asha).await, 500);

    // A daily limit says what is left, and removing it lets the order through.
    f.fund(&f.asha, 9_500).await;
    let limit = w
        .put(
            &format!("/v1/wallets/{}/limit", f.asha),
            &f.accountant,
            &json!({"limit": 1_000}),
        )
        .await;
    assert_eq!(
        (limit.status, limit.body["dailyLimit"].clone()),
        (StatusCode::OK, json!(1_000))
    );
    assert_eq!(
        f.order(&f.asha, &[(&dal, 1)], None).await.body["outcome"],
        "paid"
    );
    let over = f.order(&f.asha, &[(&dal, 1)], None).await;
    assert_eq!(
        (
            over.body["reason"].clone(),
            over.body["amount"].clone(),
            over.body["message"].clone()
        ),
        (
            json!("limit"),
            json!(200),
            json!("That is over the daily limit.")
        )
    );
    let lifted = w
        .put(
            &format!("/v1/wallets/{}/limit", f.asha),
            &f.accountant,
            &json!({}),
        )
        .await;
    assert_eq!(lifted.body["dailyLimit"], json!(null));
    assert_eq!(
        f.order(&f.asha, &[(&dal, 1)], None).await.body["outcome"],
        "paid"
    );

    // Off the menu, whatever the reason: retired, switched off, not today's weekday.
    let weekday = (1i64 << 7) - 1;
    let today_mask: i64 = f
        .world
        .count("select 1 << extract(dow from (now() at time zone 'UTC'))::int")
        .await;
    let other_days = f
        .dish(
            "Weekend dish",
            "snack",
            100,
            json!({"weekdays": weekday & !today_mask}),
        )
        .await;
    let off = f
        .dish("Switched off", "snack", 100, json!({"available": false}))
        .await;
    let gone = f.dish("Retired", "snack", 100, json!({})).await;
    w.post(
        &format!("/v1/menus/items/{gone}/retire"),
        &f.admin,
        &json!({}),
    )
    .await;
    for (id, name) in [
        (&other_days, "Weekend dish"),
        (&off, "Switched off"),
        (&gone, "Retired"),
    ] {
        let reply = f.order(&f.asha, &[(id, 1)], None).await;
        assert_eq!(
            (reply.body["reason"].clone(), reply.body["message"].clone()),
            (
                json!("off_menu"),
                json!(format!("{name} is not on the menu today."))
            ),
            "{name}"
        );
    }
    // An id that is no dish, or a dish of another institution.
    let theirs = f.world.owner.clone();
    let foreign: String = sqlx::query_scalar("insert into canteen_item (id, workspace_id, name, slot, price) values ('3f2c1a9e-0000-4000-8000-0000000000bb', 'w-bbbbbbbb', 'Foreign', 'lunch', 100) returning id")
        .fetch_one(&theirs).await.unwrap();
    for id in [foreign.as_str(), "3f2c1a9e-0000-4000-8000-0000000000cc"] {
        let reply = f.order(&f.asha, &[(id, 1)], None).await;
        assert_eq!(
            (reply.body["reason"].clone(), reply.body["message"].clone()),
            (
                json!("off_menu"),
                json!("A dish on the order is not on the menu.")
            )
        );
    }
    // A student who is not on the register or who is another institution's.
    for student in [f.other.as_str(), "3f2c1a9e-0000-4000-8000-0000000000dd"] {
        let reply = f.order(student, &[(&dal, 1)], None).await;
        assert_eq!(
            (reply.status, reply.body["detail"].as_str()),
            (
                StatusCode::NOT_FOUND,
                Some("That person is not on the register.")
            ),
            "{student}"
        );
    }
    // Empty orders, a dish twice, silly quantities.
    for (lines, message) in [
        (json!([]), "Add something to the order."),
        (
            json!([{"itemId": dal, "qty": 1}, {"itemId": dal, "qty": 2}]),
            "Each dish goes on the order once; change its quantity instead.",
        ),
        (json!([{"itemId": dal, "qty": 0}]), "Order at least one."),
        (
            json!([{"itemId": dal, "qty": 21}]),
            "Order at most 20 of a dish.",
        ),
        (
            json!([{"itemId": dal, "qty": 1.5}]),
            "Give a whole number of portions.",
        ),
        (
            json!([{"itemId": "x", "qty": 1}]),
            "Choose a dish from the menu.",
        ),
        (
            json!([null]),
            "each value in nested property lines must be either object or array",
        ),
    ] {
        let reply = w
            .post(
                "/v1/canteen/orders",
                &f.till,
                &json!({"studentId": f.asha, "lines": lines}),
            )
            .await;
        assert_eq!(
            (reply.status, reply.body["detail"].as_str()),
            (StatusCode::BAD_REQUEST, Some(message)),
            "{lines}"
        );
    }
    f.books_agree().await;
}

pub(crate) async fn what_a_student_must_not_eat(f: &Fx) {
    let w = &f.world;
    let peanut = f
        .dish(
            "Peanut slice",
            "snack",
            200,
            json!({"allergens": ["peanuts"], "diets": ["vegetarian"]}),
        )
        .await;
    let plain = f
        .dish("Plain bun", "snack", 100, json!({"diets": ["vegan"]}))
        .await;
    let unchecked = f
        .dish("Mystery pie", "snack", 100, json!({"checked": false}))
        .await;
    f.fund(&f.asha, 5_000).await;
    f.fund(&f.ben, 5_000).await;
    let put = |student: &str, body: serde_json::Value| {
        let path = format!("/v1/diets/{student}");
        async move { w.put(&path, &f.admin, &body).await }
    };
    put(
        &f.asha,
        json!({"allergens": ["peanuts"], "diets": ["vegan"], "note": "private"}),
    )
    .await;

    // A dish with the allergen is not sold, and the refusal says why and is logged.
    let refused = f.order(&f.asha, &[(&peanut, 1)], None).await;
    assert_eq!(refused.status, StatusCode::OK);
    assert_eq!(refused.body["outcome"], "blocked");
    assert_eq!(
        refused.body["message"],
        "Not sold: Peanut slice contains peanuts and is not vegan."
    );
    assert_eq!(
        refused.body["blocks"][0]["reasons"],
        json!(["Peanut slice contains peanuts and is not vegan."])
    );
    assert_eq!(f.world.count("select count(*) from canteen_order").await, 0);
    let log = w
        .get("/v1/wallets/log?kind=sale.blocked", &f.accountant)
        .await;
    assert_eq!(log.body["total"], 1);
    assert_eq!(
        log.body["events"][0]["summary"],
        "A sale to Asha Student1 was refused: Peanut slice contains peanuts and is not vegan."
    );
    assert!(
        !log.body.to_string().contains("private"),
        "the note stays out of the log"
    );
    assert_eq!(w.get("/v1/canteen/today", &f.till).await.body["blocked"], 1);
    // One unfit dish refuses the whole order.
    let mixed = f.order(&f.asha, &[(&plain, 1), (&peanut, 1)], None).await;
    assert_eq!(mixed.body["outcome"], "blocked");
    assert_eq!(f.balance(&f.asha).await, 5_000);
    // Someone with a diet cannot have a dish nobody has checked; someone with none can.
    let hold = f.order(&f.asha, &[(&unchecked, 1)], None).await;
    assert_eq!(
        hold.body["message"],
        "Not sold: Mystery pie has not had its ingredients checked."
    );
    assert_eq!(
        f.order(&f.ben, &[(&unchecked, 1)], None).await.body["outcome"],
        "paid"
    );
    assert_eq!(
        f.order(&f.asha, &[(&plain, 1)], None).await.body["outcome"],
        "paid"
    );
    // The counter's lookup carries the lists but not the note.
    let pupil = &w.get("/v1/canteen/pupils?q=asha", &f.till).await.body["pupils"][0];
    assert_eq!(
        (pupil["allergens"].clone(), pupil["diets"].clone()),
        (json!(["peanuts"]), json!(["vegan"]))
    );
    assert!(pupil.get("note").is_none());
    // Their record changing changes what is sold.
    put(&f.asha, json!({"allergens": [], "diets": []})).await;
    assert_eq!(
        f.order(&f.asha, &[(&peanut, 1)], None).await.body["outcome"],
        "paid"
    );
    put(&f.asha, json!({"allergens": [], "diets": ["vegetarian"]})).await;
    assert_eq!(
        f.order(&f.asha, &[(&peanut, 1)], None).await.body["outcome"],
        "paid",
        "a peanut slice is vegetarian"
    );
    put(&f.asha, json!({"allergens": [], "diets": ["halal"]})).await;
    let halal = f.order(&f.asha, &[(&peanut, 1)], None).await;
    assert_eq!(
        halal.body["message"],
        "Not sold: Peanut slice is not halal."
    );
    // A dish changed to hold an allergen is not sold from then on.
    put(&f.ben, json!({"allergens": ["milk"], "diets": []})).await;
    assert_eq!(
        f.order(&f.ben, &[(&plain, 1)], None).await.body["outcome"],
        "paid"
    );
    let saved = w.put(&format!("/v1/menus/items/{plain}"), &f.admin, &json!({"name": "Plain bun", "slot": "snack", "price": 100, "allergens": ["milk"], "diets": [], "checked": true, "planMeal": false, "available": true})).await;
    assert_eq!(saved.status, StatusCode::OK);
    assert_eq!(
        f.order(&f.ben, &[(&plain, 1)], None).await.body["outcome"],
        "blocked"
    );
    f.books_agree().await;
}

pub(crate) async fn an_order_sent_twice(f: &Fx) {
    let w = &f.world;
    let dal = f.dish("Dal rice", "lunch", 800, json!({})).await;
    f.fund(&f.asha, 10_000).await;
    f.fund(&f.ben, 10_000).await;

    let key = "till-0001-abcdef";
    let first = f.order(&f.asha, &[(&dal, 1)], Some(key)).await;
    assert_eq!(
        (first.status, first.body["outcome"].clone()),
        (StatusCode::OK, json!("paid"))
    );
    assert!(first.headers.get("idempotent-replay").is_none());
    // The same request again is the same order, answered from the first, charged once.
    let again = f.order(&f.asha, &[(&dal, 1)], Some(key)).await;
    assert_eq!(again.status, StatusCode::OK);
    assert_eq!(
        again
            .headers
            .get("idempotent-replay")
            .map(|v| v.to_str().unwrap()),
        Some("true")
    );
    assert_eq!(again.body["message"], "Order 1 was already taken.");
    assert_eq!(again.body["order"]["id"], first.body["order"]["id"]);
    assert_eq!(f.world.count("select count(*) from canteen_order").await, 1);
    assert_eq!(f.balance(&f.asha).await, 9_200);
    // The Idempotency-Key header names the attempt too, and wins over the body.
    let by_header = w
        .call(
            "POST",
            "/v1/canteen/orders",
            Some(&f.till),
            &[("idempotency-key", "header-key-0001")],
            Some(&json!({"studentId": f.asha, "lines": [{"itemId": dal, "qty": 1}]})),
        )
        .await;
    let replay = w
        .call("POST", "/v1/canteen/orders", Some(&f.till), &[("idempotency-key", "header-key-0001")], Some(&json!({"studentId": f.asha, "lines": [{"itemId": dal, "qty": 1}], "clientRequestId": "other-body-key"})))
        .await;
    assert_eq!(by_header.body["order"]["id"], replay.body["order"]["id"]);
    let bad_header = w
        .call(
            "POST",
            "/v1/canteen/orders",
            Some(&f.till),
            &[("idempotency-key", "short")],
            Some(&json!({"studentId": f.asha, "lines": [{"itemId": dal, "qty": 1}]})),
        )
        .await;
    assert_eq!(
        (bad_header.status, bad_header.body["detail"].as_str()),
        (
            StatusCode::BAD_REQUEST,
            Some("That request id is not in a usable form.")
        )
    );
    // The same id for other content is a conflict, not a replay; so is another student's.
    let other_content = f.order(&f.asha, &[(&dal, 2)], Some(key)).await;
    assert_eq!(
        (other_content.status, other_content.code()),
        (StatusCode::CONFLICT, "idempotency-key-reused")
    );
    assert_eq!(
        other_content.body["detail"],
        "That request id was used for another order."
    );
    let other_student = f.order(&f.ben, &[(&dal, 1)], Some(key)).await;
    assert_eq!(other_student.status, StatusCode::CONFLICT);
    // The first answer comes back even when the wallet could no longer pay for it.
    f.world
        .post(
            "/v1/wallets/adjustments",
            &f.accountant,
            &json!({"studentId": f.asha, "delta": -9_000, "reason": "Drained"}),
        )
        .await;
    let still = f.order(&f.asha, &[(&dal, 1)], Some(key)).await;
    assert_eq!(still.body["outcome"], "paid");
    assert_eq!(f.world.count("select count(*) from canteen_order").await, 2);
    // Five copies arriving together are one order.
    let copies =
        super::support::join_all(5, |_| f.order(&f.ben, &[(&dal, 1)], Some("burst-key-0001")))
            .await;
    let orders: std::collections::HashSet<String> = copies
        .iter()
        .map(|r| r.body["order"]["id"].as_str().unwrap_or("none").to_owned())
        .collect();
    assert_eq!(
        orders.len(),
        1,
        "{:?}",
        copies
            .iter()
            .map(|r| (r.status, r.body.clone()))
            .collect::<Vec<_>>()
    );
    assert!(copies.iter().all(|r| r.status == StatusCode::OK));
    assert_eq!(f.world.count("select count(*) from canteen_order where student_id = '00000000-0000-4000-8000-000000000002'").await, 1);
    assert_eq!(f.balance(&f.ben).await, 9_200);
    // The same key sent for two students at once: one wins, the other is told it is taken.
    let two = super::support::join_all(2, |i| {
        let student = if i == 0 {
            f.asha.clone()
        } else {
            f.ben.clone()
        };
        let dal = dal.clone();
        async move { f.order(&student, &[(&dal, 1)], Some("race-key-0001")).await }
    })
    .await;
    assert_eq!(
        two.iter().filter(|r| r.body["outcome"] == "paid").count(),
        1,
        "{:?}",
        two.iter()
            .map(|r| (r.status, r.body.clone()))
            .collect::<Vec<_>>()
    );
    assert!(two.iter().any(|r| r.status == StatusCode::CONFLICT));
    f.books_agree().await;
}
