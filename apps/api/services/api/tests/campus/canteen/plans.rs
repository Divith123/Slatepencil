//! Meal plans, as in `canteen-books.e2e-spec.ts` ("meal plans") and `canteen-counter.e2e-spec.ts`
//! ("meal plans at the counter").

use http::StatusCode;
use serde_json::{Value, json};

use super::{Fx, Put};

async fn days(f: &Fx, from: i64, to: i64) -> (String, String) {
    let day = |n: i64| async move {
        sqlx::query_scalar::<_, String>("select ((now() at time zone 'UTC')::date + $1::int)::text")
            .bind(i32::try_from(n).unwrap())
            .fetch_one(&f.world.owner)
            .await
            .unwrap()
    };
    (day(from).await, day(to).await)
}

async fn plan(f: &Fx, name: &str, slot: &str, price: i64) -> String {
    let made = f
        .world
        .post(
            "/v1/menus/plans",
            &f.admin,
            &json!({"name": name, "slot": slot, "price": price}),
        )
        .await;
    assert_eq!(made.status, StatusCode::CREATED, "{}", made.body);
    made.body["id"].as_str().unwrap().to_owned()
}

async fn enrol(f: &Fx, student: &str, plan: &str, from: &str, to: &str) -> super::Reply {
    f.world
        .post(
            "/v1/canteen/enrolments",
            &f.till,
            &json!({"studentId": student, "planId": plan, "fromDay": from, "toDay": to}),
        )
        .await
}

pub(crate) async fn meal_plans(f: &Fx) {
    let w = &f.world;
    let lunch = plan(f, "Lunch plan", "lunch", 5_000).await;
    let (today, week) = days(f, 0, 6).await;
    f.fund(&f.asha, 6_000).await;

    // Paid for from the wallet in one step; where it stands is shown.
    let made = enrol(f, &f.asha, &lunch, &today, &week).await;
    assert_eq!(made.status, StatusCode::CREATED, "{}", made.body);
    assert_eq!(
        (
            made.body["state"].clone(),
            made.body["planName"].clone(),
            made.body["price"].clone(),
            made.body["studentName"].clone(),
            made.body["admissionNumber"].clone()
        ),
        (
            json!("running"),
            json!("Lunch plan"),
            json!(5_000),
            json!("Asha Student1"),
            json!("A-1")
        )
    );
    assert_eq!(f.balance(&f.asha).await, 1_000);
    let line = &w
        .get("/v1/canteen/ledger?kind=plan", &f.accountant)
        .await
        .body["entries"][0];
    assert_eq!(
        (line["delta"].clone(), line["note"].clone()),
        (json!(-5_000), json!("Lunch plan"))
    );
    let log = w
        .get("/v1/wallets/log?kind=plan.enrolled", &f.accountant)
        .await;
    assert!(
        log.body["events"][0]["summary"]
            .as_str()
            .unwrap()
            .starts_with("Asha Student1 took the plan Lunch plan, ")
    );

    // Refused when the wallet cannot pay, and nothing of it is kept.
    let breakfast = plan(f, "Breakfast plan", "breakfast", 5_000).await;
    let poor = enrol(f, &f.asha, &breakfast, &today, &week).await;
    assert_eq!(
        (poor.status, poor.body["detail"].as_str()),
        (
            StatusCode::CONFLICT,
            Some("The wallet does not hold enough for this plan.")
        )
    );
    assert_eq!(
        f.world
            .count("select count(*) from canteen_enrolment")
            .await,
        1
    );
    // Dates: not in the past, not backwards, not for years, not overlapping the same meal.
    let (yesterday, far) = days(f, -1, 500).await;
    let (tomorrow, later) = days(f, 1, 10).await;
    f.fund(&f.ben, 50_000).await;
    for (from, to, message) in [
        (
            yesterday.as_str(),
            week.as_str(),
            "A plan cannot start on a day that has passed.",
        ),
        (
            week.as_str(),
            today.as_str(),
            "The plan cannot end before it starts.",
        ),
        (
            today.as_str(),
            far.as_str(),
            "A plan runs for at most 400 days.",
        ),
    ] {
        let reply = enrol(f, &f.ben, &lunch, from, to).await;
        assert_eq!(
            (reply.status, reply.body["detail"].as_str()),
            (StatusCode::BAD_REQUEST, Some(message))
        );
    }
    let clash = enrol(f, &f.asha, &lunch, &tomorrow, &later).await;
    assert_eq!(
        (clash.status, clash.body["detail"].as_str()),
        (
            StatusCode::BAD_REQUEST,
            Some("They already have a plan for that meal on some of those days.")
        )
    );
    let bad = w.post("/v1/canteen/enrolments", &f.till, &json!({"studentId": f.ben, "planId": lunch, "fromDay": "2026-13-45", "toDay": "2026-13-46"})).await;
    assert_eq!(
        bad.body["detail"],
        "Give the first and last day of the plan."
    );
    let different = enrol(f, &f.ben, &breakfast, &tomorrow, &later).await;
    assert_eq!(different.status, StatusCode::CREATED);
    // A retired plan, an unknown plan and another institution's student.
    let old = plan(f, "Old plan", "dinner", 100).await;
    w.post(
        &format!("/v1/menus/plans/{old}/retire"),
        &f.admin,
        &json!({}),
    )
    .await;
    assert_eq!(
        enrol(f, &f.ben, &old, &tomorrow, &later).await.body["detail"],
        "That plan is no longer offered."
    );
    assert_eq!(
        enrol(
            f,
            &f.ben,
            "3f2c1a9e-0000-4000-8000-0000000000ee",
            &tomorrow,
            &later
        )
        .await
        .status,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        enrol(f, &f.other, &lunch, &tomorrow, &later).await.status,
        StatusCode::NOT_FOUND
    );

    // Bought once when many sign-ups for the same dates arrive together.
    let dinner = plan(f, "Dinner plan", "dinner", 1_000).await;
    let results =
        super::support::join_all(5, |_| enrol(f, &f.ben, &dinner, &tomorrow, &later)).await;
    assert_eq!(
        results
            .iter()
            .filter(|r| r.status == StatusCode::CREATED)
            .count(),
        1,
        "{:?}",
        results.iter().map(|r| r.status).collect::<Vec<_>>()
    );
    // What was bought is kept when the plan is changed or withdrawn afterwards.
    w.put(
        &format!("/v1/menus/plans/{dinner}"),
        &f.admin,
        &json!({"name": "Dinner plan", "slot": "dinner", "price": 9_999}),
    )
    .await;
    w.post(
        &format!("/v1/menus/plans/{dinner}/retire"),
        &f.admin,
        &json!({}),
    )
    .await;
    let listed = w
        .get(
            &format!("/v1/canteen/enrolments?studentId={}", f.ben),
            &f.till,
        )
        .await;
    assert!(
        listed.body["enrolments"]
            .as_array()
            .unwrap()
            .iter()
            .any(|e| e["planName"] == "Dinner plan" && e["price"] == 1_000)
    );
    // Filters by where the plan stands.
    assert_eq!(
        w.get("/v1/canteen/enrolments?state=running", &f.till)
            .await
            .body["total"],
        1
    );
    assert_eq!(
        w.get("/v1/canteen/enrolments?state=upcoming", &f.till)
            .await
            .body["total"],
        2
    );
    assert_eq!(
        w.get("/v1/canteen/enrolments?state=ended", &f.till)
            .await
            .body["total"],
        0
    );
    assert_eq!(
        w.get("/v1/canteen/enrolments?state=nope", &f.till)
            .await
            .status,
        StatusCode::BAD_REQUEST
    );

    // Cancelled before it starts: refunded in full; once begun: no refund. Once, however many try.
    let upcoming = listed.body["enrolments"]
        .as_array()
        .unwrap()
        .iter()
        .find(|e| e["planName"] == "Dinner plan")
        .unwrap()["id"]
        .as_str()
        .unwrap()
        .to_owned();
    let before = f.balance(&f.ben).await;
    let cancel_path = format!("/v1/wallets/enrolments/{upcoming}/cancel");
    let cancel_path = &cancel_path;
    let tries = super::support::join_all(4, |_| async move {
        w.post(cancel_path, &f.accountant, &json!({})).await
    })
    .await;
    assert_eq!(
        tries.iter().filter(|r| r.status == StatusCode::OK).count(),
        1
    );
    assert_eq!(
        tries
            .iter()
            .filter(|r| r.status == StatusCode::CONFLICT)
            .count(),
        3
    );
    assert_eq!(f.balance(&f.ben).await, before + 1_000);
    let running = made.body["id"].as_str().unwrap();
    let begun = w
        .post(
            &format!("/v1/wallets/enrolments/{running}/cancel"),
            &f.accountant,
            &json!({}),
        )
        .await;
    assert_eq!(
        (begun.status, begun.body["state"].clone()),
        (StatusCode::OK, json!("cancelled"))
    );
    assert_eq!(
        f.balance(&f.asha).await,
        1_000,
        "a plan that had begun is not refunded"
    );
    let log = w
        .get("/v1/wallets/log?kind=plan.cancelled", &f.accountant)
        .await;
    let summaries: Vec<&str> = log.body["events"]
        .as_array()
        .unwrap()
        .iter()
        .map(|e| e["summary"].as_str().unwrap())
        .collect();
    assert!(
        summaries.contains(&"The plan Dinner plan of Asha Student2 was cancelled and refunded."),
        "{summaries:?}"
    );
    assert!(summaries.contains(
        &"The plan Lunch plan of Asha Student1 was cancelled, with no refund as it had started."
    ));
    assert_eq!(
        w.post(
            "/v1/wallets/enrolments/3f2c1a9e-0000-4000-8000-0000000000ee/cancel",
            &f.accountant,
            &json!({})
        )
        .await
        .status,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        w.post(
            &format!("/v1/wallets/enrolments/{running}/cancel"),
            &f.owner_b,
            &json!({})
        )
        .await
        .status,
        StatusCode::NOT_FOUND
    );
    f.books_agree().await;
}

pub(crate) async fn plans_at_the_counter(f: &Fx) {
    let w = &f.world;
    let lunch_plan = plan(f, "Lunch plan", "lunch", 5_000).await;
    let (today, week) = days(f, 0, 30).await;
    let dal = f
        .dish("Dal rice", "lunch", 800, json!({"planMeal": true}))
        .await;
    let plain = f
        .dish("Plain rice", "lunch", 300, json!({"planMeal": false}))
        .await;
    let tea = f.dish("Tea", "snack", 150, json!({"planMeal": true})).await;
    f.fund(&f.asha, 20_000).await;
    assert_eq!(
        enrol(f, &f.asha, &lunch_plan, &today, &week).await.status,
        StatusCode::CREATED
    );
    assert_eq!(f.balance(&f.asha).await, 15_000);
    let pupil = |body: &Value| body["pupils"][0]["coveredToday"].clone();
    assert_eq!(
        pupil(&w.get("/v1/canteen/pupils?q=asha", &f.till).await.body),
        json!(["lunch"])
    );

    // The covered portion is free; the second lunch of the day is charged; a different meal or a
    // dish that is not a plan meal is charged too.
    let first = f.order(&f.asha, &[(&dal, 1)], None).await;
    assert_eq!(
        (
            first.body["order"]["total"].clone(),
            first.body["order"]["lines"][0]["coveredQty"].clone()
        ),
        (json!(0), json!(1))
    );
    assert_eq!(
        f.balance(&f.asha).await,
        15_000,
        "a covered meal costs nothing"
    );
    assert_eq!(
        f.lines("purchase").await,
        0,
        "no money line for an order that cost nothing"
    );
    assert_eq!(
        pupil(&w.get("/v1/canteen/pupils?q=asha", &f.till).await.body),
        json!([]),
        "the day's lunch is used"
    );
    let second = f.order(&f.asha, &[(&dal, 1), (&tea, 1)], None).await;
    assert_eq!(
        second.body["order"]["total"], 950,
        "the second lunch and the tea are charged"
    );
    let two = f.order(&f.asha, &[(&plain, 2)], None).await;
    assert_eq!(two.body["order"]["total"], 600);
    f.books_agree().await;
    // Refunding the covered order gives the meal back.
    let covered = first.body["order"]["id"].as_str().unwrap();
    let refunded = w
        .post(
            &format!("/v1/wallets/orders/{covered}/refund"),
            &f.accountant,
            &json!({"reason": "Wrong"}),
        )
        .await;
    assert_eq!(refunded.status, StatusCode::OK, "{}", refunded.body);
    assert_eq!(
        pupil(&w.get("/v1/canteen/pupils?q=asha", &f.till).await.body),
        json!(["lunch"])
    );
    f.books_agree().await;
    // Once the plan is cancelled it covers nothing.
    let id: String = sqlx::query_scalar("select id from canteen_enrolment limit 1")
        .fetch_one(&f.world.owner)
        .await
        .unwrap();
    w.post(
        &format!("/v1/wallets/enrolments/{id}/cancel"),
        &f.accountant,
        &json!({}),
    )
    .await;
    assert_eq!(
        pupil(&w.get("/v1/canteen/pupils?q=asha", &f.till).await.body),
        json!([])
    );
    let after = f.order(&f.asha, &[(&dal, 1)], None).await;
    assert_eq!(after.body["order"]["total"], 800);
    // A meal is covered once however many orders race for it.
    sqlx::query("update canteen_enrolment set status = 'active', cancelled_at = null, cancelled_by_name = ''").execute(&f.world.owner).await.unwrap();
    sqlx::query("delete from canteen_cover")
        .execute(&f.world.owner)
        .await
        .unwrap();
    let racing = super::support::join_all(5, |_| f.order(&f.asha, &[(&dal, 1)], None)).await;
    let free = racing
        .iter()
        .filter(|r| r.body["order"]["total"] == 0)
        .count();
    assert_eq!(
        free,
        1,
        "{:?}",
        racing
            .iter()
            .map(|r| r.body.to_string())
            .collect::<Vec<_>>()
    );
    assert_eq!(f.world.count("select count(*) from canteen_cover").await, 1);
}
