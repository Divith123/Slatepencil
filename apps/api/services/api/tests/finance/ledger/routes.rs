//! The ledger routes: the chart, the journal, the trial balance and corrections.

use http::StatusCode;
use serde_json::{Value, json};

use crate::{
    finance_kit::{A, support::join_all},
    fixture::Ledgerfx,
};

/// `n` receipts of 4,000 each against bills the books never saw, so the entries are the receipts'.
/// Returns the entry of each.
async fn receipts(f: &Ledgerfx, n: u32) -> Vec<String> {
    let mut entries = Vec::new();
    for i in 1..=n {
        let student = f.student(i).await;
        f.w()
            .charge(A, &student, i, "Tuition", 10_000, "2026-06-01")
            .await;
        let paid = f
            .keyed(
                "/v1/fees/payments",
                &f.accountant,
                &format!("route-payment-{i}"),
                &json!({"studentId": student, "amount": 4_000, "method": "cash"}),
            )
            .await;
        assert_eq!(paid.status, StatusCode::CREATED, "{}", paid.body);
        let id: String =
            sqlx::query_scalar("select id from ledger_journal where idempotency_key = $1")
                .bind(format!(
                    "fee.payment:{}",
                    paid.body["receipt"]["id"].as_str().unwrap()
                ))
                .fetch_one(&f.w().owner)
                .await
                .unwrap();
        entries.push(id);
    }
    entries
}

fn rows(reply: &crate::finance_kit::support::Reply) -> Vec<i64> {
    reply.body["journals"]
        .as_array()
        .unwrap()
        .iter()
        .map(|j| j["seq"].as_i64().unwrap())
        .collect()
}

pub(crate) async fn the_chart_the_journal_and_the_trial_balance(f: &Ledgerfx) {
    let w = f.w();
    let empty = w.get("/v1/ledger/accounts", &f.owner).await;
    assert_eq!(empty.status, StatusCode::OK, "{}", empty.body);
    assert_eq!(
        (
            empty.body["currency"].clone(),
            empty.body["accounts"].clone()
        ),
        (json!("USD"), json!([]))
    );
    let entries = receipts(f, 5).await;

    let first = w.get("/v1/ledger/journal?limit=2", &f.owner).await;
    assert_eq!(first.status, StatusCode::OK, "{}", first.body);
    assert_eq!(
        (rows(&first), first.body["nextAfterSeq"].clone()),
        (vec![1, 2], json!(2))
    );
    let second = w
        .get("/v1/ledger/journal?limit=2&afterSeq=2", &f.owner)
        .await;
    assert_eq!(
        (rows(&second), second.body["nextAfterSeq"].clone()),
        (vec![3, 4], json!(4))
    );
    let last = w
        .get("/v1/ledger/journal?limit=2&afterSeq=4", &f.owner)
        .await;
    assert_eq!(
        (rows(&last), last.body["nextAfterSeq"].clone()),
        (vec![5], Value::Null)
    );
    // A page that ends exactly where the journal ends has no next page.
    let exact = w.get("/v1/ledger/journal?limit=5", &f.owner).await;
    assert_eq!(
        (rows(&exact), exact.body["nextAfterSeq"].clone()),
        (vec![1, 2, 3, 4, 5], Value::Null)
    );
    let almost = w.get("/v1/ledger/journal?limit=4", &f.owner).await;
    assert_eq!(
        (rows(&almost), almost.body["nextAfterSeq"].clone()),
        (vec![1, 2, 3, 4], json!(4))
    );
    let head = &first.body["journals"][0];
    assert_eq!(
        (
            head["sourceType"].clone(),
            head["total"].clone(),
            head["lineCount"].clone(),
            head["policyVersion"].clone()
        ),
        (
            json!("fee.payment"),
            json!(4_000),
            json!(2),
            json!("fees.v1")
        )
    );
    assert_eq!(head["reversedBy"], Value::Null);
    let by_source = w
        .get(
            &format!(
                "/v1/ledger/journal?sourceId={}",
                head["sourceId"].as_str().unwrap()
            ),
            &f.owner,
        )
        .await;
    assert_eq!(rows(&by_source), vec![1]);
    assert_eq!(
        rows(
            &w.get("/v1/ledger/journal?sourceType=fee.payment", &f.owner)
                .await
        )
        .len(),
        5
    );
    assert_eq!(
        rows(
            &w.get("/v1/ledger/journal?sourceType=payroll.run", &f.owner)
                .await
        )
        .len(),
        0
    );
    assert_eq!(
        rows(&w.get("/v1/ledger/journal?from=2999-01-01", &f.owner).await).len(),
        0
    );
    assert_eq!(
        rows(&w.get("/v1/ledger/journal?to=2000-01-01", &f.owner).await).len(),
        0
    );
    for bad in [
        "limit=0",
        "limit=201",
        "limit=abc",
        "afterSeq=-1",
        "afterSeq=1.5",
        "from=2026-13-01",
        "to=yesterday",
        "from=2026-02-30",
    ] {
        let refused = w.get(&format!("/v1/ledger/journal?{bad}"), &f.owner).await;
        assert_eq!(
            refused.status,
            StatusCode::BAD_REQUEST,
            "{bad}: {}",
            refused.body
        );
    }

    let one = w
        .get(&format!("/v1/ledger/journal/{}", entries[0]), &f.owner)
        .await;
    assert_eq!(one.status, StatusCode::OK, "{}", one.body);
    let lines = one.body["lines"].as_array().unwrap();
    let shape: Vec<(&str, &str, i64)> = lines
        .iter()
        .map(|l| {
            (
                l["accountCode"].as_str().unwrap(),
                l["side"].as_str().unwrap(),
                l["amount"].as_i64().unwrap(),
            )
        })
        .collect();
    assert_eq!(shape, [("1000", "debit", 4_000), ("1200", "credit", 4_000)]);
    assert_eq!(lines[0]["accountName"], json!("Cash on hand"));
    assert_eq!(one.body["id"], json!(entries[0]));
    for missing in ["not-an-id", "00000000-0000-4000-8000-00000000dead"] {
        assert_eq!(
            w.get(&format!("/v1/ledger/journal/{missing}"), &f.owner)
                .await
                .status,
            StatusCode::NOT_FOUND
        );
    }

    let trial = w.get("/v1/ledger/trial-balance", &f.owner).await;
    assert_eq!(trial.status, StatusCode::OK, "{}", trial.body);
    assert_eq!(trial.body["balanced"], json!(true));
    let shape: Vec<(&str, i64, i64)> = trial.body["rows"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| {
            (
                r["code"].as_str().unwrap(),
                r["debitBalance"].as_i64().unwrap(),
                r["creditBalance"].as_i64().unwrap(),
            )
        })
        .collect();
    assert_eq!(shape, [("1000", 20_000, 0), ("1200", 0, 20_000)]);
    assert_eq!(
        trial.body["totals"],
        json!([{"currency": "USD", "debit": 20_000, "credit": 20_000}])
    );
    let early = w
        .get("/v1/ledger/trial-balance?asOf=2000-01-01", &f.owner)
        .await;
    assert_eq!(
        (
            early.body["rows"].clone(),
            early.body["balanced"].clone(),
            early.body["asOf"].clone()
        ),
        (json!([]), json!(true), json!("2000-01-01"))
    );
    let late = w
        .get("/v1/ledger/trial-balance?asOf=2999-12-31", &f.owner)
        .await;
    assert_eq!(late.body["totals"], trial.body["totals"]);
    // The receipts are dated today: a day counts up to and including its own end.
    let (today, yesterday): (String, String) = sqlx::query_as(
        "select (now() at time zone 'UTC')::date::text, ((now() at time zone 'UTC')::date - 1)::text",
    )
    .fetch_one(&f.w().owner)
    .await
    .unwrap();
    let on_the_day = w
        .get(&format!("/v1/ledger/trial-balance?asOf={today}"), &f.owner)
        .await;
    assert_eq!(on_the_day.body["totals"], trial.body["totals"]);
    let day_before = w
        .get(
            &format!("/v1/ledger/trial-balance?asOf={yesterday}"),
            &f.owner,
        )
        .await;
    assert_eq!(
        day_before.body["rows"],
        json!([]),
        "nothing was posted before today"
    );
    let from_today = w
        .get(&format!("/v1/ledger/journal?from={today}"), &f.owner)
        .await;
    assert_eq!(rows(&from_today).len(), 5);
    let to_yesterday = w
        .get(&format!("/v1/ledger/journal?to={yesterday}"), &f.owner)
        .await;
    assert_eq!(rows(&to_yesterday).len(), 0);
    for bad in ["asOf=tomorrow", "asOf=2026-02-30", "asOf=2026-1-1"] {
        assert_eq!(
            w.get(&format!("/v1/ledger/trial-balance?{bad}"), &f.owner)
                .await
                .status,
            StatusCode::BAD_REQUEST,
            "{bad}"
        );
    }

    let chart = w.get("/v1/ledger/accounts", &f.owner).await;
    let codes: Vec<&str> = chart.body["accounts"]
        .as_array()
        .unwrap()
        .iter()
        .map(|a| a["code"].as_str().unwrap())
        .collect();
    assert_eq!(
        codes,
        [
            "1000", "1010", "1200", "1900", "2100", "2200", "2210", "4000", "4100", "5100", "5200",
            "5300"
        ]
    );
    let account = json!({"code": "6100", "name": " Printing ", "kind": "expense"});
    let made = w.post("/v1/ledger/accounts", &f.owner, &account).await;
    assert_eq!(made.status, StatusCode::CREATED, "{}", made.body);
    assert_eq!(
        (
            made.body["code"].clone(),
            made.body["name"].clone(),
            made.body["system"].clone(),
            made.body["currency"].clone()
        ),
        (json!("6100"), json!("Printing"), json!(false), json!("USD"))
    );
    let again = w
        .post(
            "/v1/ledger/accounts",
            &f.admin,
            &json!({"code": "6100", "name": "Printing", "kind": "expense"}),
        )
        .await;
    assert_eq!(again.status, StatusCode::OK, "{}", again.body);
    assert_eq!(
        again
            .headers
            .get("idempotent-replay")
            .and_then(|v| v.to_str().ok()),
        Some("true")
    );
    assert_eq!(again.body["id"], made.body["id"]);
    let clash = w
        .post(
            "/v1/ledger/accounts",
            &f.owner,
            &json!({"code": "6100", "name": "Postage", "kind": "expense"}),
        )
        .await;
    assert_eq!(
        (clash.status, clash.code()),
        (StatusCode::CONFLICT, "account-code-taken")
    );
    for (body, sentence) in [
        (
            json!({"code": "1000", "name": "Mine", "kind": "asset"}),
            "That code is kept for the accounts the system opens. Choose another.",
        ),
        (
            json!({"code": "1200.EUR", "name": "Mine", "kind": "asset"}),
            "That code is kept for the accounts the system opens. Choose another.",
        ),
        (
            json!({"code": "6 200", "name": "Mine", "kind": "asset"}),
            "A code can use letters, digits and . _ : - only.",
        ),
        (
            json!({"name": "Mine", "kind": "asset"}),
            "Give the account a code.",
        ),
        (
            json!({"code": "6200", "kind": "asset"}),
            "Give the account a name.",
        ),
        (
            json!({"code": "6200", "name": "Mine", "kind": "money"}),
            "Choose asset, liability, equity, income or expense.",
        ),
        (
            json!({"code": "6200", "name": "Mine"}),
            "Choose what the account stands for.",
        ),
        (
            json!({"code": "6200", "name": "Mine", "kind": "asset", "currency": "usd"}),
            "A currency is three capital letters, like USD.",
        ),
        (
            json!({"code": "x".repeat(33), "name": "Mine", "kind": "asset"}),
            "Keep the code under 32 characters.",
        ),
    ] {
        let refused = w.post("/v1/ledger/accounts", &f.owner, &body).await;
        assert_eq!(
            refused.status,
            StatusCode::BAD_REQUEST,
            "{body}: {}",
            refused.body
        );
        assert_eq!(refused.body["message"], json!(sentence), "{body}");
    }
    assert_eq!(
        w.count("select count(*) from record_activity where kind = 'ledger.account.opened'")
            .await,
        1
    );
    assert_eq!(w.count("select count(*) from ledger_account").await, 13);
}

pub(crate) async fn who_may_read_and_who_may_write(f: &Ledgerfx) {
    let w = f.w();
    let entries = receipts(f, 1).await;
    let entry = format!("/v1/ledger/journal/{}", entries[0]);
    let reads = [
        "/v1/ledger/accounts",
        "/v1/ledger/journal",
        entry.as_str(),
        "/v1/ledger/trial-balance",
    ];
    for path in reads {
        assert_eq!(w.get(path, &f.owner).await.status, StatusCode::OK, "{path}");
        assert_eq!(
            w.get(path, &f.accountant).await.status,
            StatusCode::OK,
            "{path}: accounting.view"
        );
        for denied in [&f.teacher, &f.guardian, &f.front_desk, &f.till] {
            assert_eq!(
                w.get(path, denied).await.status,
                StatusCode::FORBIDDEN,
                "{path}"
            );
        }
        assert_eq!(
            w.call("GET", path, None, &[], None).await.status,
            StatusCode::UNAUTHORIZED,
            "{path}"
        );
    }
    let open = json!({"code": "6100", "name": "Printing", "kind": "expense"});
    let reverse = json!({"reason": "Posted to the wrong year"});
    for denied in [&f.accountant, &f.teacher, &f.till] {
        assert_eq!(
            w.post("/v1/ledger/accounts", denied, &open).await.status,
            StatusCode::FORBIDDEN
        );
        assert_eq!(
            w.post(&format!("{entry}/reverse"), denied, &reverse)
                .await
                .status,
            StatusCode::FORBIDDEN
        );
    }
    assert_eq!(
        w.call("POST", "/v1/ledger/accounts", None, &[], Some(&open))
            .await
            .status,
        StatusCode::UNAUTHORIZED
    );
    assert_eq!(
        w.count("select count(*) from ledger_journal where reversal_of is not null")
            .await,
        0
    );
    assert_eq!(
        w.count("select count(*) from ledger_account where code = '6100'")
            .await,
        0
    );
}

pub(crate) async fn corrections_are_made_once(f: &Ledgerfx) {
    let w = f.w();
    let entries = receipts(f, 3).await;
    let entry = &entries[0];
    let path = format!("/v1/ledger/journal/{entry}/reverse");
    let body = json!({"reason": "Posted to the wrong year"});
    let before = f.footprint().await;

    for (bad, sentence) in [
        (json!({}), "Say why the entry is being corrected."),
        (
            json!({"reason": "no"}),
            "Say why the entry is being corrected.",
        ),
        (
            json!({"reason": "x".repeat(201)}),
            "Keep the reason under 200 characters.",
        ),
    ] {
        let refused = w.post(&path, &f.owner, &bad).await;
        assert_eq!(
            (refused.status, refused.body["message"].clone()),
            (StatusCode::BAD_REQUEST, json!(sentence)),
            "{bad}"
        );
    }
    for (bad, what) in [
        (
            json!({"reason": "Posted to the wrong year", "ledgerDate": "2000-01-01"}),
            "before the entry",
        ),
        (
            json!({"reason": "Posted to the wrong year", "ledgerDate": "2999-01-01"}),
            "in the future",
        ),
        (
            json!({"reason": "Posted to the wrong year", "ledgerDate": "2026-02-30"}),
            "not a day",
        ),
    ] {
        let refused = w.post(&path, &f.owner, &bad).await;
        assert_eq!(
            refused.status,
            StatusCode::BAD_REQUEST,
            "{what}: {}",
            refused.body
        );
    }
    assert_eq!(
        w.post("/v1/ledger/journal/not-an-id/reverse", &f.owner, &body)
            .await
            .status,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        w.post(
            "/v1/ledger/journal/00000000-0000-4000-8000-00000000dead/reverse",
            &f.owner,
            &body
        )
        .await
        .status,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        f.footprint().await,
        before,
        "refused corrections write nothing"
    );

    let made = f.keyed(&path, &f.owner, "correct-entry-1", &body).await;
    assert_eq!(made.status, StatusCode::CREATED, "{}", made.body);
    assert_eq!(made.body["reversalOf"], json!(entry));
    assert_eq!(made.body["policyVersion"], json!("ledger.v1"));
    let sides: Vec<(&str, &str, i64)> = made.body["lines"]
        .as_array()
        .unwrap()
        .iter()
        .map(|l| {
            (
                l["accountCode"].as_str().unwrap(),
                l["side"].as_str().unwrap(),
                l["amount"].as_i64().unwrap(),
            )
        })
        .collect();
    assert_eq!(
        sides,
        [("1000", "credit", 4_000), ("1200", "debit", 4_000)],
        "the mirror of the receipt"
    );
    let original = w
        .get(&format!("/v1/ledger/journal/{entry}"), &f.owner)
        .await;
    assert_eq!(original.body["reversedBy"], made.body["id"]);
    assert_eq!(
        original.body["lines"].as_array().unwrap().len(),
        2,
        "the original is as it was"
    );
    assert_eq!(
        w.count("select count(*) from record_activity where kind = 'ledger.journal.reversed'")
            .await,
        1
    );
    let after_first = f.footprint().await;

    let replay = f.keyed(&path, &f.owner, "correct-entry-1", &body).await;
    assert_eq!(replay.status, StatusCode::OK, "{}", replay.body);
    assert_eq!(
        replay
            .headers
            .get("idempotent-replay")
            .and_then(|v| v.to_str().ok()),
        Some("true")
    );
    assert_eq!(replay.body["id"], made.body["id"]);
    let reused = f
        .keyed(
            &path,
            &f.owner,
            "correct-entry-1",
            &json!({"reason": "A different reason"}),
        )
        .await;
    assert_eq!(
        (reused.status, reused.code()),
        (StatusCode::CONFLICT, "idempotency-key-reused")
    );
    let second = w
        .post(&path, &f.admin, &json!({"reason": "Somebody else, later"}))
        .await;
    assert_eq!(
        (second.status, second.code()),
        (StatusCode::CONFLICT, "already-reversed"),
        "{}",
        second.body
    );
    let again = w.post(&path, &f.owner, &body).await;
    assert_eq!(
        (again.status, again.code()),
        (StatusCode::CONFLICT, "already-reversed"),
        "a retry without a key is a second correction"
    );
    let of_reversal = w
        .post(
            &format!(
                "/v1/ledger/journal/{}/reverse",
                made.body["id"].as_str().unwrap()
            ),
            &f.owner,
            &body,
        )
        .await;
    assert_eq!(
        (of_reversal.status, of_reversal.code()),
        (StatusCode::CONFLICT, "reversal-of-reversal")
    );
    assert_eq!(
        f.footprint().await,
        after_first,
        "none of those wrote anything"
    );

    // Many people at once: one correction lands. Each entry takes a moment to write, so all five
    // have looked and found no correction before any of them has made one.
    let target = format!("/v1/ledger/journal/{}/reverse", entries[1]);
    let target = &target;
    f.slow_inserts("ledger_journal", 150).await;
    let replies = join_all(5, |i| async move {
        let who = if i % 2 == 0 { &f.owner } else { &f.admin };
        w.post(
            target,
            who,
            &json!({"reason": format!("Correction number {i}")}),
        )
        .await
    })
    .await;
    f.quick_inserts("ledger_journal").await;
    let created = replies
        .iter()
        .filter(|r| r.status == StatusCode::CREATED)
        .count();
    let turned_away = replies
        .iter()
        .filter(|r| r.status == StatusCode::CONFLICT && r.code() == "already-reversed")
        .count();
    assert_eq!((created, turned_away), (1, 4));
    assert_eq!(
        w.count("select count(*) from ledger_journal where reversal_of is not null")
            .await,
        2
    );
    let trial = w.get("/v1/ledger/trial-balance", &f.owner).await;
    assert_eq!(trial.body["balanced"], json!(true));
    assert_eq!(
        f.nets().await["1200"],
        -4_000,
        "two of three receipts undone"
    );
}

pub(crate) async fn another_institution_sees_nothing(f: &Ledgerfx) {
    let w = f.w();
    let entries = receipts(f, 2).await;
    let own = w.get("/v1/ledger/journal", &f.owner_b).await;
    assert_eq!(own.status, StatusCode::OK, "{}", own.body);
    assert_eq!(own.body["journals"], json!([]));
    assert_eq!(
        w.get("/v1/ledger/accounts", &f.owner_b).await.body["accounts"],
        json!([])
    );
    assert_eq!(
        w.get("/v1/ledger/trial-balance", &f.owner_b).await.body["rows"],
        json!([])
    );
    let theirs = format!("/v1/ledger/journal/{}", entries[0]);
    assert_eq!(
        w.get(&theirs, &f.owner_b).await.status,
        StatusCode::NOT_FOUND,
        "never 403"
    );
    let reverse = w
        .post(
            &format!("{theirs}/reverse"),
            &f.owner_b,
            &json!({"reason": "Not yours to correct"}),
        )
        .await;
    assert_eq!(reverse.status, StatusCode::NOT_FOUND);
    assert_eq!(
        w.count("select count(*) from ledger_journal where reversal_of is not null")
            .await,
        0
    );
    let made = w
        .post(
            "/v1/ledger/accounts",
            &f.owner_b,
            &json!({"code": "6100", "name": "Printing", "kind": "expense"}),
        )
        .await;
    assert_eq!(
        made.status,
        StatusCode::CREATED,
        "codes belong to the institution: {}",
        made.body
    );
    assert_eq!(
        w.get("/v1/ledger/accounts", &f.owner).await.body["accounts"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|a| a["code"] == json!("6100"))
            .count(),
        0
    );
    // Without row-level security the application keeps the line itself.
    let bare = w.without_rls();
    assert_eq!(
        bare.get(&theirs, &f.owner_b).await.status,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        bare.get("/v1/ledger/journal", &f.owner_b).await.body["journals"],
        json!([])
    );
}
