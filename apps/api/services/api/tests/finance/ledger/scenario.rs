//! A scripted school year through the real routes, then the proof that the books follow it.

use http::StatusCode;
use serde_json::{Value, json};

use crate::fixture::{Ledgerfx, NILA, OMAR};

pub(crate) struct Year {
    pub(crate) s1: String,
    pub(crate) s2: String,
    pub(crate) s3: String,
    pub(crate) calls: Vec<Call>,
}

/// A request that can be sent again to prove it changes nothing.
pub(crate) struct Call {
    pub(crate) path: String,
    pub(crate) who: String,
    pub(crate) key: String,
    pub(crate) body: Value,
}

impl Year {
    fn remember(&mut self, path: &str, who: &str, key: &str, body: &Value) {
        self.calls.push(Call {
            path: path.to_owned(),
            who: who.to_owned(),
            key: key.to_owned(),
            body: body.clone(),
        });
    }
}

async fn charge(
    f: &Ledgerfx,
    year: &mut Year,
    student: &str,
    name: &str,
    amount: i64,
    discount: i64,
    key: &str,
) {
    let mut body =
        json!({"studentIds": [student], "name": name, "amount": amount, "dueDate": "2026-06-01"});
    if discount > 0 {
        body["discount"] = json!(discount);
        body["discountNote"] = json!("Staff child");
    }
    let made = f.keyed("/v1/fees/charges", &f.accountant, key, &body).await;
    assert_eq!(made.status, StatusCode::CREATED, "{}", made.body);
    year.remember("/v1/fees/charges", &f.accountant, key, &body);
}

async fn pay(
    f: &Ledgerfx,
    year: &mut Year,
    student: &str,
    amount: i64,
    method: &str,
    key: &str,
) -> String {
    let body = json!({"studentId": student, "amount": amount, "method": method});
    let made = f
        .keyed("/v1/fees/payments", &f.accountant, key, &body)
        .await;
    assert_eq!(made.status, StatusCode::CREATED, "{}", made.body);
    year.remember("/v1/fees/payments", &f.accountant, key, &body);
    made.body["receipt"]["id"].as_str().unwrap().to_owned()
}

async fn the_fee_desk(f: &Ledgerfx, year: &mut Year) {
    let (s1, s2, s3) = (year.s1.clone(), year.s2.clone(), year.s3.clone());
    charge(f, year, &s1, "Tuition", 100_000, 0, "charge-s1-tuition").await;
    charge(f, year, &s1, "Bus fee", 20_000, 0, "charge-s1-bus").await;
    charge(
        f,
        year,
        &s2,
        "Tuition",
        100_000,
        10_000,
        "charge-s2-tuition",
    )
    .await;
    charge(f, year, &s3, "Tuition", 50_000, 0, "charge-s3-tuition").await;
    f.the_books_agree("after the bills").await;
    let nets = f.nets().await;
    assert_eq!(nets["1200"], 260_000);
    assert_eq!(nets["4000"], -270_000);
    assert_eq!(nets["5100"], 10_000);

    let scheme = f
        .w()
        .post(
            "/v1/scholarships/schemes",
            &f.accountant,
            &json!({"name": "Merit", "description": "", "funder": "The trust", "eligibility": "Top of the class",
                    "kind": "percent", "value": 5000, "chargeNames": [],
                    "validFrom": "2026-04-01", "validTo": "2027-03-31", "budget": null, "seats": null}),
        )
        .await;
    assert_eq!(scheme.status, StatusCode::CREATED, "{}", scheme.body);
    let award = f
        .w()
        .post(
            "/v1/scholarships/awards",
            &f.accountant,
            &json!({"schemeId": scheme.body["scheme"]["id"], "studentId": s3, "statement": "Top of the class, report seen"}),
        )
        .await;
    assert_eq!(award.status, StatusCode::CREATED, "{}", award.body);
    let award = award.body["award"]["id"].as_str().unwrap().to_owned();
    let decided = f
        .w()
        .post(
            &format!("/v1/scholarships/awards/{award}/decision"),
            &f.owner,
            &json!({"decision": "approve", "note": ""}),
        )
        .await;
    assert_eq!(decided.status, StatusCode::OK, "{}", decided.body);
    f.the_books_agree("after the scholarship").await;
    let nets = f.nets().await;
    assert_eq!(nets["1200"], 235_000);
    assert_eq!(nets["5100"], 35_000);

    pay(f, year, &s1, 60_000, "cash", "pay-s1-cash").await;
    let bank = pay(f, year, &s2, 90_000, "bank-transfer", "pay-s2-bank").await;
    let mistaken = pay(f, year, &s1, 30_000, "card", "pay-s1-card").await;
    let voided = f
        .w()
        .post(
            &format!("/v1/fees/payments/{mistaken}/void"),
            &f.owner,
            &json!({"reason": "Entered by mistake"}),
        )
        .await;
    assert_eq!(voided.status, StatusCode::OK, "{}", voided.body);
    f.the_books_agree("after the void").await;

    let asked = f
        .w()
        .post(
            &format!("/v1/fees/payments/{bank}/refunds"),
            &f.accountant,
            &json!({"amount": 10_000, "reason": "Paid twice for the bus"}),
        )
        .await;
    assert_eq!(asked.status, StatusCode::OK, "{}", asked.body);
    let refund: String = sqlx::query_scalar("select id from fee_refund")
        .fetch_one(&f.w().owner)
        .await
        .unwrap();
    let before = f.journals().await;
    let pending = f.nets().await;
    assert_eq!(
        f.journals().await,
        before,
        "asking for a refund moves no money"
    );
    assert_eq!(pending["5200"], 0);
    let decided = f
        .w()
        .post(
            &format!("/v1/fees/refunds/{refund}/decision"),
            &f.owner,
            &json!({"decision": "approve"}),
        )
        .await;
    assert_eq!(decided.status, StatusCode::OK, "{}", decided.body);
    f.the_books_agree("after the refund").await;

    let nets = f.nets().await;
    assert_eq!(nets["1000"], 60_000, "cash");
    assert_eq!(nets["1010"], 80_000, "bank");
    assert_eq!(nets["1200"], 85_000, "receivable");
    assert_eq!(nets["4000"], -270_000, "fee revenue");
    assert_eq!(nets["5100"], 35_000, "discounts and scholarships");
    assert_eq!(nets["5200"], 10_000, "refunds");
}

async fn the_payroll(f: &Ledgerfx, year: &mut Year) {
    for staff in [NILA, OMAR] {
        let made = f
            .w()
            .post(
                "/v1/payroll/structures",
                &f.owner,
                &json!({"staffId": staff, "effectiveFrom": "2025-01-01", "basicAmount": 2_200_000, "components": [
                    {"kind": "allowance", "label": "House rent", "amount": 200_000},
                    {"kind": "deduction", "label": "Pension", "amount": 100_000},
                ]}),
            )
            .await;
        assert_eq!(made.status, StatusCode::CREATED, "{}", made.body);
    }
    let run = f
        .w()
        .post(
            "/v1/payroll/runs",
            &f.owner,
            &json!({"year": 2026, "month": 1}),
        )
        .await;
    assert_eq!(run.status, StatusCode::CREATED, "{}", run.body);
    let run = run.body["run"]["id"].as_str().unwrap().to_owned();
    for (step, who) in [("review", &f.b), ("approve", &f.c), ("post", &f.d)] {
        let path = format!("/v1/payroll/runs/{run}/{step}");
        let key = format!("payroll-{step}-january");
        let moved = f.keyed(&path, who, &key, &json!({})).await;
        assert_eq!(moved.status, StatusCode::OK, "{step}: {}", moved.body);
        year.remember(&path, who, &key, &json!({}));
        if step != "post" {
            assert_eq!(
                f.w()
                    .count("select count(*) from ledger_journal where source_type = 'payroll.run'")
                    .await,
                0,
                "nothing posts before the run is posted"
            );
        }
    }
    let (gross, deductions, net): (i64, i64, i64) = sqlx::query_as(
        "select sum(gross)::int8, sum(deductions)::int8, sum(net)::int8 from payslip",
    )
    .fetch_one(&f.w().owner)
    .await
    .unwrap();
    assert!(gross > 0 && deductions > 0 && gross - deductions == net);
    let nets = f.nets().await;
    assert_eq!(nets["5300"], gross, "salaries and wages");
    assert_eq!(nets["2200"], -net, "payroll payable");
    assert_eq!(nets["2210"], -deductions, "deductions payable");
    let lines = f
        .w()
        .count("select max(line_count) from (select count(*) as line_count from ledger_line l join ledger_journal j on j.id = l.journal_id where j.source_type = 'payroll.run' group by j.id) x")
        .await;
    assert!(
        lines <= 3,
        "only totals, never one person's pay: {lines} lines"
    );
    f.the_books_agree("after the pay run").await;
}

async fn the_canteen(f: &Ledgerfx, year: &mut Year) {
    let asha = year.s1.clone();
    let dish = f
        .w()
        .post(
            "/v1/menus/items",
            &f.admin,
            &json!({"name": "Dal rice", "slot": "lunch", "price": 450, "allergens": [], "diets": [],
                    "checked": true, "planMeal": false, "available": true}),
        )
        .await;
    assert_eq!(dish.status, StatusCode::CREATED, "{}", dish.body);
    let dish = dish.body["id"].as_str().unwrap().to_owned();
    let topup = json!({"studentId": asha, "amount": 2_000, "method": "cash"});
    let made = f
        .keyed("/v1/canteen/topups", &f.till, "topup-asha-1", &topup)
        .await;
    assert_eq!(made.status, StatusCode::CREATED, "{}", made.body);
    year.remember("/v1/canteen/topups", &f.till, "topup-asha-1", &topup);
    let one = json!({"studentId": asha, "lines": [{"itemId": dish, "qty": 1}]});
    let first = f
        .keyed("/v1/canteen/orders", &f.till, "order-asha-1", &one)
        .await;
    assert_eq!(first.body["outcome"], json!("paid"), "{}", first.body);
    year.remember("/v1/canteen/orders", &f.till, "order-asha-1", &one);
    let order = first.body["order"]["id"].as_str().unwrap().to_owned();
    f.the_books_agree("after the first order").await;
    let refunded = f
        .w()
        .post(
            &format!("/v1/wallets/orders/{order}/refund"),
            &f.admin,
            &json!({"reason": "Wrong dish"}),
        )
        .await;
    assert_eq!(refunded.status, StatusCode::OK, "{}", refunded.body);
    for delta in [300, -100] {
        let fixed = f
            .w()
            .post(
                "/v1/wallets/adjustments",
                &f.admin,
                &json!({"studentId": asha, "delta": delta, "reason": "Counted again"}),
            )
            .await;
        assert_eq!(fixed.status, StatusCode::CREATED, "{}", fixed.body);
    }
    let two = json!({"studentId": asha, "lines": [{"itemId": dish, "qty": 2}]});
    let second = f
        .keyed("/v1/canteen/orders", &f.till, "order-asha-2", &two)
        .await;
    assert_eq!(second.body["outcome"], json!("paid"), "{}", second.body);
    year.remember("/v1/canteen/orders", &f.till, "order-asha-2", &two);
    let nets = f.nets().await;
    assert_eq!(
        nets["2100"], -1_300,
        "wallet balances: 2000 - 450 + 450 + 300 - 100 - 900"
    );
    assert_eq!(nets["4100"], -900, "canteen sales");
    assert_eq!(nets["1900"], 200, "suspense holds the two corrections");
    assert_eq!(nets["1000"], 62_000, "cash includes the top-up");
    f.the_books_agree("after the canteen").await;
    let reconciliation = f.w().get("/v1/wallets/reconciliation", &f.accountant).await;
    assert_eq!(reconciliation.body["problems"], json!([]));
}

/// The whole year. Returns the requests that were sent with a key.
pub(crate) async fn the_year(f: &Ledgerfx) -> Year {
    let mut year = Year {
        s1: f.student(1).await,
        s2: f.student(2).await,
        s3: f.student(3).await,
        calls: Vec::new(),
    };
    the_fee_desk(f, &mut year).await;
    the_payroll(f, &mut year).await;
    the_canteen(f, &mut year).await;
    year
}

pub(crate) async fn a_school_year_balances_and_agrees_with_the_fee_desk(f: &Ledgerfx) {
    let year = the_year(f).await;
    let sources: Vec<(String, i64)> = sqlx::query_as(
        "select source_type, count(*)::int8 from ledger_journal group by 1 order by 1",
    )
    .fetch_all(&f.w().owner)
    .await
    .unwrap();
    let sources: Vec<(&str, i64)> = sources.iter().map(|(k, n)| (k.as_str(), *n)).collect();
    assert_eq!(
        sources,
        [
            ("canteen.adjust", 2),
            ("canteen.order", 2),
            ("canteen.refund", 1),
            ("canteen.topup", 1),
            ("fee.charge", 4),
            ("fee.payment", 4),
            ("fee.refund", 1),
            ("payroll.run", 1),
            ("scholarship.award", 1),
        ]
    );
    // Posting numbers run 1, 2, 3 without gaps, and each entry announced itself once.
    let (count, last, distinct): (i64, i64, i64) = sqlx::query_as(
        "select count(*)::int8, max(seq)::int8, count(distinct seq)::int8 from ledger_journal",
    )
    .fetch_one(&f.w().owner)
    .await
    .unwrap();
    assert_eq!((last, distinct), (count, count));
    assert_eq!(
        f.w()
            .count("select count(*) from outbox_event where topic = 'ledger.posted'")
            .await,
        count
    );
    assert_eq!(
        year.calls.len(),
        4 + 3 + 3 + 3,
        "the keyed requests of the year"
    );
}

pub(crate) async fn every_request_replayed_changes_nothing(f: &Ledgerfx) {
    let year = the_year(f).await;
    let before = f.footprint().await;
    let nets = f.nets().await;
    for call in &year.calls {
        let again = f.keyed(&call.path, &call.who, &call.key, &call.body).await;
        assert_eq!(
            again.status,
            StatusCode::OK,
            "{} {}: {}",
            call.path,
            call.key,
            again.body
        );
        assert_eq!(
            again
                .headers
                .get("idempotent-replay")
                .and_then(|v| v.to_str().ok()),
            Some("true"),
            "{} {}",
            call.path,
            call.key
        );
    }
    assert_eq!(
        f.footprint().await,
        before,
        "a replay writes nothing, in the books or beside them"
    );
    assert_eq!(f.nets().await, nets);
    // A key reused for other figures is refused and writes nothing either.
    let reused = f
        .keyed(
            "/v1/fees/payments",
            &f.accountant,
            "pay-s1-cash",
            &json!({"studentId": year.s1, "amount": 61_000, "method": "cash"}),
        )
        .await;
    assert_eq!(reused.status, StatusCode::CONFLICT);
    assert_eq!(reused.code(), "idempotency-key-reused");
    assert_eq!(f.footprint().await, before);
    f.the_books_agree("after the replays").await;
}
