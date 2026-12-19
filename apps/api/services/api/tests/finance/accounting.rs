//! Accounting end to end: the period's figures, its journal (and the file the books take it in) and
//! the log of refunds, voids and concessions, on a private PostgreSQL, as the unprivileged role with
//! row-level security on. Nothing is stored by accounting, so every figure is checked against the
//! receipts, refunds and pay runs it was read from.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::too_many_lines
)]

#[path = "../kits/finance/mod.rs"]
mod finance_kit;

use finance_kit::{A, Fx, class, fixture, learner, raw_get};
use http::StatusCode;
use persistence::testing::TempPostgres;
use serde_json::json;

const RLS: [&str; 3] = [
    include_str!("../../../../crates/persistence/rls/parts/finance/fees.sql"),
    include_str!("../../../../crates/persistence/rls/parts/finance/scholarships.sql"),
    include_str!("../../../../crates/persistence/rls/parts/finance/accounting.sql"),
];

const PERIOD: &str = "from=2025-03-01&to=2025-03-31";

async fn fx(server: &TempPostgres) -> Fx {
    fixture(server, &RLS).await
}

/// A March of 2025: bills, receipts (one voided), refunds (one approved, one waiting) and a posted
/// month of pay. Returns the ids of the two receipts that count.
struct March {
    first: String,
    voided: String,
    refund: String,
}

async fn march(f: &Fx) -> March {
    let w = &f.world;
    class(
        w,
        A,
        "00000000-0000-4000-a000-000000000005",
        "Class 5",
        5,
        &[],
    )
    .await;
    let student = learner(w, A, 1, "Asha", None, None, "active").await;
    w.charge(A, &student, 1, "Lab, term 1", 3000, "2025-03-10")
        .await;
    sqlx::query("update fee_charge set discount = 500, discount_note = 'staff child' where name = 'Lab, term 1'")
        .execute(&w.owner)
        .await
        .unwrap();
    w.charge(A, &student, 2, "Bus", 1000, "2025-03-20").await;
    w.charge(A, &student, 3, "Later", 2000, "2025-04-15").await;
    let pay = |amount: i64, method: &str, on: &str| json!({"studentId": student, "amount": amount, "method": method, "paidOn": on});
    let first = w
        .post(
            "/v1/fees/payments",
            &f.accountant,
            &pay(2000, "cash", "2025-03-12"),
        )
        .await;
    let second = w
        .post(
            "/v1/fees/payments",
            &f.accountant,
            &pay(1500, "card", "2025-03-14"),
        )
        .await;
    let voided = w
        .post(
            "/v1/fees/payments",
            &f.accountant,
            &pay(700, "cash", "2025-03-16"),
        )
        .await;
    for reply in [&first, &second, &voided] {
        assert_eq!(reply.status, StatusCode::CREATED, "{}", reply.body);
    }
    let id = |reply: &finance_kit::support::Reply| {
        reply.body["receipt"]["id"].as_str().unwrap().to_owned()
    };
    let (first, second, voided) = (id(&first), id(&second), id(&voided));
    let void = w
        .post(
            &format!("/v1/fees/payments/{voided}/void"),
            &f.owner,
            &json!({"reason": "Taken twice"}),
        )
        .await;
    assert_eq!(void.status, StatusCode::OK, "{}", void.body);

    let refund = "00000000-0000-4000-b000-000000000001".to_owned();
    for (id, payment, amount, status, raised, decided) in [
        (
            &refund,
            &second,
            300,
            "approved",
            "2025-03-15 09:00",
            Some("2025-03-15 20:30"),
        ),
        (
            &"00000000-0000-4000-b000-000000000002".to_owned(),
            &first,
            100,
            "pending",
            "2025-03-18 09:00",
            None,
        ),
        (
            &"00000000-0000-4000-b000-000000000003".to_owned(),
            &first,
            50,
            "rejected",
            "2025-03-17 08:00",
            Some("2025-03-17 10:00"),
        ),
    ] {
        sqlx::query(
            "insert into fee_refund (id, workspace_id, payment_id, amount, reason, status, raised_by_name, raised_at,
                                     decided_by_name, decided_at, decision_note)
             values ($1, $2, $3, $4, 'Wrong class', $5, 'Person accountant', $6::timestamp,
                     $7, $8::timestamp, $9)",
        )
        .bind(id)
        .bind(A)
        .bind(payment)
        .bind(amount)
        .bind(status)
        .bind(raised)
        .bind(if decided.is_some() { "Person owner" } else { "" })
        .bind(decided)
        .bind(if decided.is_some() { "Agreed" } else { "" })
        .execute(&w.owner)
        .await
        .unwrap();
    }

    sqlx::query(
        "insert into staff_member (id, workspace_id, first_name) values ('staff-1', $1, 'Teacher')",
    )
    .bind(A)
    .execute(&w.owner)
    .await
    .unwrap();
    for (run, month, status, posted) in [
        ("run-posted", 3, "posted", Some("2025-03-31 10:00")),
        ("run-draft", 4, "draft", None),
    ] {
        sqlx::query("insert into pay_run (id, workspace_id, year, month, status, posted_at) values ($1, $2, 2025, $3, $4, $5::timestamp)")
            .bind(run)
            .bind(A)
            .bind(month)
            .bind(status)
            .bind(posted)
            .execute(&w.owner)
            .await
            .unwrap();
        sqlx::query("insert into payslip (id, workspace_id, run_id, staff_id, gross, deductions, net) values ($1, $2, $3, 'staff-1', 1000, 100, 900)")
            .bind(format!("slip-{run}"))
            .bind(A)
            .bind(run)
            .execute(&w.owner)
            .await
            .unwrap();
    }
    March {
        first,
        voided,
        refund,
    }
}

async fn who_may_do_what(f: &Fx) {
    let w = &f.world;
    for path in [
        "/v1/accounting/summary",
        "/v1/accounting/journal",
        "/v1/accounting/journal.csv",
        "/v1/accounting/adjustments",
    ] {
        for allowed in [&f.accountant, &f.owner] {
            assert_eq!(raw_get(w, path, allowed).await.0, StatusCode::OK, "{path}");
        }
        for denied in [&f.teacher, &f.front_desk, &f.guardian] {
            assert_eq!(
                w.get(path, denied).await.status,
                StatusCode::FORBIDDEN,
                "{path}"
            );
        }
        assert_eq!(
            w.call("GET", path, None, &[], None).await.status,
            StatusCode::UNAUTHORIZED
        );
    }
}

async fn the_summary_adds_up_the_period(f: &Fx) {
    march(f).await;
    let reply = f
        .world
        .get(&format!("/v1/accounting/summary?{PERIOD}"), &f.accountant)
        .await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    let s = &reply.body;
    assert_eq!(
        (&s["currency"], &s["from"], &s["to"]),
        (&json!("USD"), &json!("2025-03-01"), &json!("2025-03-31"))
    );
    assert_eq!(
        (&s["billed"], &s["discounted"]),
        (&json!(4000), &json!(500)),
        "the bill after the later month is left out"
    );
    assert_eq!(
        s["received"],
        json!([{"method": "card", "count": 1, "amount": 1500}, {"method": "cash", "count": 1, "amount": 2000}])
    );
    assert_eq!(s["refunded"], 300);
    assert_eq!(s["pendingRefunds"], json!({"count": 1, "amount": 100}));
    assert_eq!(s["voided"], json!({"count": 1, "amount": 700}));
    assert_eq!(s["unreconciled"], json!({"count": 2, "amount": 3500}));
    assert_eq!((&s["debits"], &s["credits"]), (&json!(7800), &json!(7800)));
    // The summary and the journal agree: the journal's two sides are the same figure.
    let journal = f
        .world
        .get(
            &format!("/v1/accounting/journal?{PERIOD}&limit=200"),
            &f.accountant,
        )
        .await;
    let mut debits = 0;
    let mut credits = 0;
    for entry in journal.body["entries"].as_array().unwrap() {
        let side = |name: &str| -> i64 {
            entry["lines"]
                .as_array()
                .unwrap()
                .iter()
                .filter(|l| l["side"] == name)
                .map(|l| l["amount"].as_i64().unwrap())
                .sum()
        };
        assert_eq!(
            side("debit"),
            side("credit"),
            "every entry balances: {entry}"
        );
        debits += side("debit");
        credits += side("credit");
    }
    assert_eq!(debits, credits);
    // Another period is another figure: April has the later bill and nothing else.
    let april = f
        .world
        .get(
            "/v1/accounting/summary?from=2025-04-01&to=2025-04-30",
            &f.accountant,
        )
        .await;
    assert_eq!(
        (
            &april.body["billed"],
            &april.body["received"],
            &april.body["refunded"]
        ),
        (&json!(2000), &json!([]), &json!(0))
    );
    assert_eq!(
        april.body["pendingRefunds"],
        json!({"count": 1, "amount": 100}),
        "waiting refunds count whenever they were asked"
    );
    // Left out, the period is this month so far.
    let now = f.world.get("/v1/accounting/summary", &f.accountant).await;
    let today = now.body["today"].as_str().unwrap();
    assert_eq!(
        (
            now.body["from"].as_str().unwrap(),
            now.body["to"].as_str().unwrap()
        ),
        (format!("{}-01", &today[..7]).as_str(), today)
    );
}

async fn the_journal_reads_in_the_order_of_the_books(f: &Fx) {
    let m = march(f).await;
    let journal = f
        .world
        .get(&format!("/v1/accounting/journal?{PERIOD}"), &f.accountant)
        .await;
    assert_eq!(journal.status, StatusCode::OK, "{}", journal.body);
    assert_eq!(
        (&journal.body["total"], &journal.body["currency"]),
        (&json!(6), &json!("USD"))
    );
    let entries = journal.body["entries"].as_array().unwrap();
    let labels: Vec<(&str, &str, &str)> = entries
        .iter()
        .map(|e| {
            (
                e["date"].as_str().unwrap(),
                e["kind"].as_str().unwrap(),
                e["label"].as_str().unwrap(),
            )
        })
        .collect();
    assert_eq!(
        labels,
        [
            ("2025-03-10", "charge", "Charge Lab, term 1"),
            ("2025-03-12", "payment", "Receipt R-0001"),
            ("2025-03-14", "payment", "Receipt R-0002"),
            ("2025-03-15", "refund", "Refund of R-0002"),
            ("2025-03-20", "charge", "Charge Bus"),
            ("2025-03-31", "payroll", "Pay run 2025-03"),
        ]
    );
    let lines = |at: usize| -> Vec<(String, String, i64)> {
        entries[at]["lines"]
            .as_array()
            .unwrap()
            .iter()
            .map(|l| {
                (
                    l["account"].as_str().unwrap().to_owned(),
                    l["side"].as_str().unwrap().to_owned(),
                    l["amount"].as_i64().unwrap(),
                )
            })
            .collect()
    };
    let line = |a: &str, s: &str, n: i64| (a.to_owned(), s.to_owned(), n);
    assert_eq!(
        lines(0),
        [
            line("receivable", "debit", 2500),
            line("discounts", "debit", 500),
            line("revenue", "credit", 3000)
        ]
    );
    assert_eq!(
        lines(1),
        [
            line("cash", "debit", 2000),
            line("receivable", "credit", 2000)
        ]
    );
    assert_eq!(
        lines(2),
        [
            line("bank", "debit", 1500),
            line("receivable", "credit", 1500)
        ],
        "a card lands in the bank"
    );
    assert_eq!(
        lines(3),
        [line("refunds", "debit", 300), line("bank", "credit", 300)],
        "money goes back out the way it came in"
    );
    assert_eq!(
        lines(5),
        [
            line("salaries", "debit", 1000),
            line("withheld", "credit", 100),
            line("bank", "credit", 900)
        ]
    );
    assert_eq!(entries[1]["sourceId"], m.first.as_str());
    assert_eq!(entries[3]["sourceId"], m.refund.as_str());
    assert!(
        !entries.iter().any(|e| e["sourceId"] == m.voided.as_str()),
        "a voided receipt posts nothing"
    );
    assert!(
        !entries.iter().any(|e| e["label"] == "Pay run 2025-04"),
        "a run that was never posted posts nothing"
    );

    // A page at a time, with the whole period counted.
    let page = f
        .world
        .get(
            &format!("/v1/accounting/journal?{PERIOD}&limit=2&offset=2"),
            &f.accountant,
        )
        .await;
    assert_eq!(page.body["total"], 6);
    assert_eq!(page.body["entries"].as_array().unwrap().len(), 2);
    assert_eq!(page.body["entries"][0]["label"], "Receipt R-0002");
    let narrow = f
        .world
        .get(
            "/v1/accounting/journal?from=2025-03-12&to=2025-03-12",
            &f.accountant,
        )
        .await;
    assert_eq!(narrow.body["total"], 1);
}

async fn the_file_for_the_books(f: &Fx) {
    march(f).await;
    let (status, headers, text) = raw_get(
        &f.world,
        &format!("/v1/accounting/journal.csv?{PERIOD}"),
        &f.accountant,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(headers["content-type"], "text/csv; charset=utf-8");
    // The application sets `no-store` on every answer (the legacy file said `private, no-store`).
    assert!(
        headers["cache-control"]
            .to_str()
            .unwrap()
            .contains("no-store")
    );
    assert_eq!(
        headers["content-disposition"],
        "attachment; filename=\"accounting-journal-2025-03-01.csv\"; filename*=UTF-8''accounting-journal-2025-03-01.csv"
    );
    let lines: Vec<&str> = text.split("\r\n").collect();
    assert_eq!(lines[0], "Date,Entry,Account,Debit (USD),Credit (USD),Memo");
    assert_eq!(
        lines[1],
        "2025-03-10,\"Charge Lab, term 1\",Fees receivable,25,,\"Lab, term 1\""
    );
    assert_eq!(
        lines[2],
        "2025-03-10,\"Charge Lab, term 1\",Discounts & concessions,5,,\"Lab, term 1\""
    );
    assert_eq!(
        lines[3],
        "2025-03-10,\"Charge Lab, term 1\",Fee revenue,,30,\"Lab, term 1\""
    );
    assert_eq!(
        lines[4],
        "2025-03-12,Receipt R-0001,Cash on hand,20,,Receipt R-0001"
    );
    assert!(!text.ends_with("\r\n"), "no line ends the file");
    assert_eq!(lines.len(), 1 + 3 + 2 + 2 + 2 + 2 + 3);
}

async fn the_adjustments_log(f: &Fx) {
    let m = march(f).await;
    let reply = f
        .world
        .get(
            &format!("/v1/accounting/adjustments?{PERIOD}"),
            &f.accountant,
        )
        .await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    let rows = reply.body["adjustments"].as_array().unwrap();
    assert_eq!(rows.len(), 5, "{rows:?}");
    let today = reply.body["today"].as_str().unwrap();
    assert_eq!(
        rows[0]["kind"], "void",
        "newest first: the receipt was voided today"
    );
    assert_eq!(rows[0]["date"], today);
    assert_eq!(
        (
            &rows[0]["label"],
            &rows[0]["amount"],
            &rows[0]["by"],
            &rows[0]["note"]
        ),
        (
            &json!("Receipt R-0003 voided"),
            &json!(700),
            &json!("Person owner"),
            &json!("Taken twice")
        )
    );
    assert_eq!(rows[0]["id"], format!("void-{}", m.voided).as_str());
    assert_eq!(
        (&rows[1]["kind"], &rows[1]["status"], &rows[1]["date"]),
        (&json!("refund"), &json!("pending"), &json!("2025-03-18"))
    );
    assert_eq!(
        rows[1]["by"], "Person accountant",
        "a refund nobody has decided is named for who asked"
    );
    assert_eq!(
        (&rows[2]["status"], &rows[2]["date"], &rows[2]["amount"]),
        (&json!("rejected"), &json!("2025-03-17"), &json!(50)),
        "a refund that was declined is on the log, and posts nothing"
    );
    assert_eq!(
        (
            &rows[3]["label"],
            &rows[3]["status"],
            &rows[3]["by"],
            &rows[3]["note"],
            &rows[3]["date"],
            &rows[3]["id"]
        ),
        (
            &json!("Refund of R-0002"),
            &json!("approved"),
            &json!("Person owner"),
            &json!("Wrong class \u{2014} Agreed"),
            &json!("2025-03-15"),
            &json!(m.refund)
        )
    );
    assert_eq!(
        (
            &rows[4]["kind"],
            &rows[4]["label"],
            &rows[4]["amount"],
            &rows[4]["note"],
            &rows[4]["date"]
        ),
        (
            &json!("discount"),
            &json!("Charge Lab, term 1"),
            &json!(500),
            &json!("staff child"),
            &json!("2025-03-10")
        )
    );
    assert!(
        rows[4].get("status").is_none(),
        "only a refund has a status"
    );
    let april = f
        .world
        .get(
            "/v1/accounting/adjustments?from=2025-04-01&to=2025-04-30",
            &f.accountant,
        )
        .await;
    assert_eq!(april.body["adjustments"], json!([]));
}

async fn days_follow_the_institutions_own_clock(f: &Fx) {
    march(f).await;
    // 20:30 in UTC is already the next morning in India.
    sqlx::query("update workspace set timezone = 'Asia/Kolkata' where id = $1")
        .bind(A)
        .execute(&f.world.owner)
        .await
        .unwrap();
    let journal = f
        .world
        .get(
            "/v1/accounting/journal?from=2025-03-15&to=2025-03-15",
            &f.accountant,
        )
        .await;
    assert_eq!(
        journal.body["total"], 0,
        "the refund went out on the 16th there"
    );
    let next = f
        .world
        .get(
            "/v1/accounting/journal?from=2025-03-16&to=2025-03-16",
            &f.accountant,
        )
        .await;
    assert_eq!(next.body["entries"][0]["label"], "Refund of R-0002");
    let summary = f
        .world
        .get(
            "/v1/accounting/summary?from=2025-03-16&to=2025-03-16",
            &f.accountant,
        )
        .await;
    assert_eq!(summary.body["refunded"], 300);
    let log = f
        .world
        .get(
            "/v1/accounting/adjustments?from=2025-03-16&to=2025-03-16",
            &f.accountant,
        )
        .await;
    let kinds: Vec<&str> = log.body["adjustments"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r["kind"].as_str().unwrap())
        .collect();
    assert_eq!(
        kinds.len(),
        2,
        "the refund of the 16th, and the receipt taken that day and voided"
    );
    assert!(kinds.contains(&"refund") && kinds.contains(&"void"));
    // A zone PostgreSQL does not know reads as UTC, as it did.
    sqlx::query("update workspace set timezone = 'Not/AZone' where id = $1")
        .bind(A)
        .execute(&f.world.owner)
        .await
        .unwrap();
    assert_eq!(
        f.world
            .get(
                "/v1/accounting/journal?from=2025-03-15&to=2025-03-15",
                &f.accountant
            )
            .await
            .body["total"],
        1
    );
}

async fn bad_queries_are_refused_in_words(f: &Fx) {
    let w = &f.world;
    for (path, sentence) in [
        (
            "/v1/accounting/summary?from=2025-2-1",
            "Choose a start date written as YYYY-MM-DD.",
        ),
        (
            "/v1/accounting/summary?to=soon",
            "Choose an end date written as YYYY-MM-DD.",
        ),
        (
            "/v1/accounting/summary?from=2025-02-30",
            "Choose a start date written as YYYY-MM-DD.",
        ),
        (
            "/v1/accounting/adjustments?to=2025-13-01",
            "Choose an end date written as YYYY-MM-DD.",
        ),
        (
            "/v1/accounting/journal.csv?from=2025-02-30",
            "Choose a start date written as YYYY-MM-DD.",
        ),
        (
            "/v1/accounting/journal?limit=0",
            "limit must not be less than 1",
        ),
        (
            "/v1/accounting/journal?offset=-1",
            "offset must not be less than 0",
        ),
        (
            "/v1/accounting/journal?limit=2.5",
            "The page size must be a whole number.",
        ),
    ] {
        let reply = w.get(path, &f.accountant).await;
        assert_eq!(
            (reply.status, reply.body["message"].as_str()),
            (StatusCode::BAD_REQUEST, Some(sentence)),
            "{path}"
        );
    }
}

async fn another_institution_sees_nothing(f: &Fx) {
    march(f).await;
    let bare = f.world.without_rls();
    for world in [&f.world, &bare] {
        let summary = world
            .get(&format!("/v1/accounting/summary?{PERIOD}"), &f.owner_b)
            .await;
        assert_eq!(
            (
                &summary.body["billed"],
                &summary.body["received"],
                &summary.body["unreconciled"]
            ),
            (&json!(0), &json!([]), &json!({"count": 0, "amount": 0}))
        );
        assert_eq!(
            world
                .get(&format!("/v1/accounting/journal?{PERIOD}"), &f.owner_b)
                .await
                .body["total"],
            0
        );
        assert_eq!(
            world
                .get(&format!("/v1/accounting/adjustments?{PERIOD}"), &f.owner_b)
                .await
                .body["adjustments"],
            json!([])
        );
    }
    let (_, _, text) = raw_get(
        &f.world,
        &format!("/v1/accounting/journal.csv?{PERIOD}"),
        &f.owner_b,
    )
    .await;
    assert_eq!(text, "Date,Entry,Account,Debit (USD),Credit (USD),Memo");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn accounting_end_to_end() {
    let server = TempPostgres::start()
        .await
        .expect("start the throwaway PostgreSQL");
    macro_rules! case {
        ($name:path) => {{
            let f = fx(&server).await;
            $name(&f).await;
        }};
    }
    case!(who_may_do_what);
    case!(the_summary_adds_up_the_period);
    case!(the_journal_reads_in_the_order_of_the_books);
    case!(the_file_for_the_books);
    case!(the_adjustments_log);
    case!(days_follow_the_institutions_own_clock);
    case!(bad_queries_are_refused_in_words);
    case!(another_institution_sees_nothing);
}
