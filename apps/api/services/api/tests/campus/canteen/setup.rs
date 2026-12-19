//! Who may do what, the menu and the plans on offer, and the diet records.

use http::StatusCode;
use serde_json::json;

use super::{A, Fx, Put};

const ID: &str = "3f2c1a9e-0000-4000-8000-000000000001";

pub(crate) async fn who_may_do_what(f: &Fx) {
    let w = &f.world;
    // Reading the counter: the till and the accountant may, a teacher and a parent may not.
    for path in [
        "/v1/canteen/today",
        "/v1/canteen/menu",
        "/v1/canteen/orders",
        "/v1/canteen/wallets",
        "/v1/canteen/ledger",
        "/v1/canteen/enrolments",
        "/v1/canteen/pupils?q=as",
    ] {
        for (cookie, status) in [
            (&f.admin, StatusCode::OK),
            (&f.till, StatusCode::OK),
            (&f.accountant, StatusCode::OK),
            (&f.teacher, StatusCode::FORBIDDEN),
            (&f.guardian, StatusCode::FORBIDDEN),
        ] {
            assert_eq!(w.get(path, cookie).await.status, status, "{path}");
        }
        assert_eq!(
            w.get(path, "garbage").await.status,
            StatusCode::UNAUTHORIZED
        );
    }
    // The books and the canteen's log belong to those who handle money.
    for path in ["/v1/wallets/reconciliation", "/v1/wallets/log"] {
        assert_eq!(
            w.get(path, &f.accountant).await.status,
            StatusCode::OK,
            "{path}"
        );
        assert_eq!(
            w.get(path, &f.till).await.status,
            StatusCode::FORBIDDEN,
            "{path}"
        );
        assert_eq!(
            w.get(path, &f.teacher).await.status,
            StatusCode::FORBIDDEN,
            "{path}"
        );
    }
    // The menu may be read by the till (menus.view) but only the admin changes it.
    assert_eq!(
        w.get("/v1/menus/items", &f.till).await.status,
        StatusCode::OK
    );
    assert_eq!(
        w.get("/v1/menus/plans", &f.till).await.status,
        StatusCode::OK
    );
    assert_eq!(
        w.get("/v1/menus/items", &f.accountant).await.status,
        StatusCode::FORBIDDEN
    );
    assert_eq!(
        w.get("/v1/diets", &f.till).await.status,
        StatusCode::FORBIDDEN
    );
    assert_eq!(w.get("/v1/diets", &f.admin).await.status, StatusCode::OK);
    let dish = json!({"name": "Tea", "slot": "snack", "price": 100, "allergens": [], "diets": [],
                      "checked": true, "planMeal": false, "available": true});
    assert_eq!(
        w.post("/v1/menus/items", &f.till, &dish).await.status,
        StatusCode::FORBIDDEN
    );
    assert_eq!(
        w.post("/v1/menus/items", &f.admin, &dish).await.status,
        StatusCode::CREATED
    );
    // Taking money and orders is the till's; refunds, corrections and limits are for those trusted
    // with money, and the till is not one of them.
    let topup = json!({"studentId": f.asha, "amount": 100, "method": "cash"});
    assert_eq!(
        w.post("/v1/canteen/topups", &f.accountant, &topup)
            .await
            .status,
        StatusCode::FORBIDDEN
    );
    assert_eq!(
        w.post("/v1/canteen/topups", &f.till, &topup).await.status,
        StatusCode::CREATED
    );
    let adjust = json!({"studentId": f.asha, "delta": -10, "reason": "Spilled"});
    assert_eq!(
        w.post("/v1/wallets/adjustments", &f.till, &adjust)
            .await
            .status,
        StatusCode::FORBIDDEN
    );
    assert_eq!(
        w.post("/v1/wallets/adjustments", &f.accountant, &adjust)
            .await
            .status,
        StatusCode::CREATED
    );
    assert_eq!(
        w.put(
            &format!("/v1/wallets/{}/limit", f.asha),
            &f.till,
            &json!({"limit": 500})
        )
        .await
        .status,
        StatusCode::FORBIDDEN
    );
    assert_eq!(
        w.post(
            &format!("/v1/wallets/orders/{ID}/refund"),
            &f.till,
            &json!({"reason": "x"})
        )
        .await
        .status,
        StatusCode::FORBIDDEN
    );
    // An address that cannot be a record is a record that does not exist.
    assert_eq!(
        w.put(
            "/v1/diets/nope",
            &f.admin,
            &json!({"allergens": [], "diets": []})
        )
        .await
        .status,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        w.post("/v1/menus/items/nope/retire", &f.admin, &json!({}))
            .await
            .status,
        StatusCode::NOT_FOUND
    );
}

pub(crate) async fn menus_and_plans_on_offer(f: &Fx) {
    let w = &f.world;
    let dal = f
        .dish(
            "Dal rice",
            "lunch",
            800,
            json!({"stock": 5, "weekdays": 62}),
        )
        .await;
    let tea = f
        .dish(
            "Tea",
            "snack",
            150,
            json!({"allergens": ["milk", "milk"], "diets": ["vegetarian"]}),
        )
        .await;
    let listed = w.get("/v1/menus/items", &f.admin).await;
    let names: Vec<&str> = listed.body["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|i| i["name"].as_str().unwrap())
        .collect();
    assert_eq!(names, ["Dal rice", "Tea"], "by meal, then name");
    let tea_row = listed.body["items"]
        .as_array()
        .unwrap()
        .iter()
        .find(|i| i["id"] == json!(tea))
        .unwrap();
    assert_eq!(
        tea_row["allergens"],
        json!(["milk"]),
        "tidied to the known values, once each"
    );
    assert_eq!(tea_row["weekdays"], json!(null));

    // A dish is written out in full each time: what the body leaves out is cleared.
    let saved = w
        .put(&format!("/v1/menus/items/{dal}"), &f.admin, &json!({
            "name": "Dal rice deluxe", "slot": "lunch", "price": 900, "allergens": ["gluten"], "diets": [],
            "checked": true, "planMeal": true, "available": true
        }))
        .await;
    assert_eq!(saved.status, StatusCode::OK, "{}", saved.body);
    assert_eq!(
        (saved.body["weekdays"].clone(), saved.body["stock"].clone()),
        (json!(null), json!(null))
    );
    let log = w
        .get("/v1/wallets/log?kind=item.saved", &f.accountant)
        .await;
    let summaries: Vec<&str> = log.body["events"]
        .as_array()
        .unwrap()
        .iter()
        .map(|e| e["summary"].as_str().unwrap())
        .collect();
    assert!(
        summaries.contains(&"Dal rice deluxe was changed (price, allergens)."),
        "{summaries:?}"
    );
    assert!(summaries.contains(&"Tea was added to the menu."));

    // Retiring takes it off sale and out of the list; restoring brings it back (still off sale).
    let retired = w
        .post(
            &format!("/v1/menus/items/{tea}/retire"),
            &f.admin,
            &json!({}),
        )
        .await;
    assert_eq!(
        (
            retired.status,
            retired.body["retired"].clone(),
            retired.body["available"].clone()
        ),
        (StatusCode::OK, json!(true), json!(false))
    );
    assert_eq!(
        w.get("/v1/menus/items", &f.admin).await.body["items"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
    assert_eq!(
        w.get("/v1/menus/items?retired=true", &f.admin).await.body["items"]
            .as_array()
            .unwrap()
            .len(),
        2
    );
    let back = w
        .post(
            &format!("/v1/menus/items/{tea}/restore"),
            &f.admin,
            &json!({}),
        )
        .await;
    assert_eq!(
        (back.body["retired"].clone(), back.body["available"].clone()),
        (json!(false), json!(false))
    );
    let kinds: Vec<String> = w.get("/v1/wallets/log", &f.accountant).await.body["events"]
        .as_array()
        .unwrap()
        .iter()
        .map(|e| e["kind"].as_str().unwrap().to_owned())
        .collect();
    assert!(kinds.contains(&"item.retired".to_owned()));

    // Sentences a form shows.
    for (body, message) in [
        (json!({}), "Give the dish a name."),
        (json!({"name": "Tea"}), "Choose the meal it is served at."),
        (
            json!({"name": "Tea", "slot": "lunch", "price": -1, "allergens": [], "diets": [], "checked": true, "planMeal": true, "available": true}),
            "A price cannot be below nothing.",
        ),
        (
            json!({"name": "Tea", "slot": "lunch", "price": 1, "allergens": ["x"], "diets": [], "checked": true, "planMeal": true, "available": true}),
            "Choose allergens from the list.",
        ),
        (
            json!({"name": "Tea", "slot": "lunch", "price": 1, "allergens": [], "diets": [], "checked": "yes", "planMeal": true, "available": true}),
            "Say whether the ingredients were checked.",
        ),
        (
            json!({"name": "Tea", "slot": "lunch", "price": 1, "allergens": [], "diets": [], "checked": true, "planMeal": true, "available": true, "weekdays": 0}),
            "Choose at least one day of the week.",
        ),
    ] {
        let reply = w.post("/v1/menus/items", &f.admin, &body).await;
        assert_eq!(
            (reply.status, reply.body["detail"].as_str()),
            (StatusCode::BAD_REQUEST, Some(message)),
            "{body}"
        );
    }
    assert_eq!(w.put(&format!("/v1/menus/items/{ID}"), &f.admin, &json!({"name": "Tea", "slot": "lunch", "price": 1, "allergens": [], "diets": [], "checked": true, "planMeal": true, "available": true})).await.status, StatusCode::NOT_FOUND);

    // Plans.
    let plan = w
        .post(
            "/v1/menus/plans",
            &f.admin,
            &json!({"name": "Lunch plan", "slot": "lunch", "price": 5000}),
        )
        .await;
    assert_eq!(plan.status, StatusCode::CREATED, "{}", plan.body);
    let id = plan.body["id"].as_str().unwrap();
    let changed = w
        .put(
            &format!("/v1/menus/plans/{id}"),
            &f.admin,
            &json!({"name": "Lunch plan", "slot": "lunch", "price": 6000, "weekdays": 62}),
        )
        .await;
    assert_eq!(
        (
            changed.body["price"].clone(),
            changed.body["weekdays"].clone()
        ),
        (json!(6000), json!(62))
    );
    assert_eq!(
        w.post(
            &format!("/v1/menus/plans/{id}/retire"),
            &f.admin,
            &json!({})
        )
        .await
        .body["retired"],
        json!(true)
    );
    assert_eq!(
        w.get("/v1/menus/plans", &f.admin).await.body["plans"],
        json!([])
    );
    assert_eq!(
        w.get("/v1/menus/plans?retired=true", &f.admin).await.body["plans"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
    assert_eq!(
        w.post(
            &format!("/v1/menus/plans/{id}/restore"),
            &f.admin,
            &json!({})
        )
        .await
        .body["retired"],
        json!(false)
    );
    let bad = w
        .post(
            "/v1/menus/plans",
            &f.admin,
            &json!({"name": "Free", "slot": "lunch", "price": 0}),
        )
        .await;
    assert_eq!(bad.body["detail"], "A plan costs something.");
    // Another institution's menu is its own.
    let theirs = w.get("/v1/menus/items?retired=true", &f.owner_b).await;
    assert_eq!(theirs.body["items"], json!([]));
    assert_eq!(
        w.post(
            &format!("/v1/menus/items/{dal}/retire"),
            &f.owner_b,
            &json!({})
        )
        .await
        .status,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        w.post(
            &format!("/v1/menus/plans/{id}/retire"),
            &f.owner_b,
            &json!({})
        )
        .await
        .status,
        StatusCode::NOT_FOUND
    );
    let _ = A;
}

pub(crate) async fn diet_records(f: &Fx) {
    let w = &f.world;
    let put = |body: serde_json::Value| async move {
        w.put(&format!("/v1/diets/{}", f.asha), &f.admin, &body)
            .await
    };
    let made = put(
        json!({"allergens": ["milk", "peanuts"], "diets": ["vegan"], "note": "  carries a pen  "}),
    )
    .await;
    assert_eq!(made.status, StatusCode::OK, "{}", made.body);
    assert_eq!(
        made.body["allergens"],
        json!(["peanuts", "milk"]),
        "in the order they are defined"
    );
    assert_eq!(
        (made.body["note"].clone(), made.body["name"].clone()),
        (json!("carries a pen"), json!("Asha Student1"))
    );
    // Only students with a record are listed; a search finds anyone.
    let listed = w.get("/v1/diets", &f.admin).await;
    assert_eq!(
        (
            listed.body["total"].clone(),
            listed.body["diets"].as_array().unwrap().len()
        ),
        (json!(1), 1)
    );
    let found = w.get("/v1/diets?q=stud", &f.admin).await;
    assert_eq!(
        found.body["diets"].as_array().unwrap().len(),
        2,
        "a search lists everyone it finds"
    );
    let short = w.get("/v1/diets?q=s", &f.admin).await;
    assert_eq!(short.body["total"], 1, "one letter is not a search");
    // The log says how much changed, never what.
    let log = w
        .get("/v1/wallets/log?kind=diet.changed", &f.accountant)
        .await;
    assert_eq!(
        log.body["events"][0]["summary"],
        "The diet record of Asha Student1 was changed: 3 added, 0 taken away."
    );
    let again = put(json!({"allergens": ["milk"], "diets": [], "note": "carries a pen"})).await;
    assert_eq!(again.status, StatusCode::OK);
    let log = w
        .get("/v1/wallets/log?kind=diet.changed", &f.accountant)
        .await;
    assert_eq!(
        log.body["events"][0]["summary"],
        "The diet record of Asha Student1 was changed: 0 added, 2 taken away."
    );
    let same = put(json!({"allergens": ["milk"], "diets": [], "note": "carries a pen"})).await;
    assert_eq!(same.status, StatusCode::OK);
    assert_eq!(
        w.get("/v1/wallets/log?kind=diet.changed", &f.accountant)
            .await
            .body["total"],
        2,
        "no change, no line"
    );
    // An empty record is removed.
    let empty = put(json!({"allergens": [], "diets": []})).await;
    assert_eq!(
        (
            empty.body["allergens"].clone(),
            empty.body["updatedAt"].clone()
        ),
        (json!([]), json!(null))
    );
    assert_eq!(w.get("/v1/diets", &f.admin).await.body["total"], 0);
    assert_eq!(f.world.count("select count(*) from canteen_diet").await, 0);
    for (body, message) in [
        (json!({}), "Choose allergens from the list."),
        (
            json!({"allergens": [], "diets": ["x"]}),
            "Choose diets from the list.",
        ),
        (
            json!({"allergens": [], "diets": [], "note": "x".repeat(301)}),
            "Keep the note under 300 characters.",
        ),
    ] {
        let reply = put(body.clone()).await;
        assert_eq!(
            (reply.status, reply.body["detail"].as_str()),
            (StatusCode::BAD_REQUEST, Some(message)),
            "{body}"
        );
    }
    // Another institution's student, a student who has left and a student who is not there.
    let theirs = w
        .put(
            &format!("/v1/diets/{}", f.other),
            &f.admin,
            &json!({"allergens": ["milk"], "diets": []}),
        )
        .await;
    assert_eq!(
        (theirs.status, theirs.body["detail"].as_str()),
        (
            StatusCode::NOT_FOUND,
            Some("That person is not on the register.")
        )
    );
    sqlx::query("update student set status = 'former' where id = $1")
        .bind(&f.ben)
        .execute(&f.world.owner)
        .await
        .unwrap();
    assert_eq!(
        w.put(
            &format!("/v1/diets/{}", f.ben),
            &f.admin,
            &json!({"allergens": ["milk"], "diets": []})
        )
        .await
        .status,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        w.get("/v1/diets?q=stud", &f.owner_b).await.body["total"],
        1,
        "only the institution's own students"
    );
}
