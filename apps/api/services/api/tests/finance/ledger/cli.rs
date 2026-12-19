//! The backfill as an operator runs it: the real binary, with the real command line.

use std::process::Command;

use serde_json::json;

use crate::{finance_kit::A, fixture::Ledgerfx};

struct Ran {
    code: Option<i32>,
    out: String,
    err: String,
}

/// Runs `ledger_backfill` with `words`, and `url` as `DATABASE_URL` when there is one.
async fn run(words: &[&str], url: Option<&str>) -> Ran {
    let words: Vec<String> = words.iter().map(|w| (*w).to_owned()).collect();
    let url = url.map(str::to_owned);
    tokio::task::spawn_blocking(move || {
        let mut command = Command::new(env!("CARGO_BIN_EXE_ledger_backfill"));
        command.args(&words).env_remove("DATABASE_URL");
        if let Some(url) = url {
            command.env("DATABASE_URL", url);
        }
        let done = command.output().unwrap();
        Ran {
            code: done.status.code(),
            out: String::from_utf8_lossy(&done.stdout).into_owned(),
            err: String::from_utf8_lossy(&done.stderr).into_owned(),
        }
    })
    .await
    .unwrap()
}

pub(crate) async fn the_command_line_forecasts_by_default_and_needs_an_institution(f: &Ledgerfx) {
    let student = f.student(1).await;
    f.w()
        .charge(A, &student, 1, "Tuition", 10_000, "2026-06-01")
        .await;
    let paid = f
        .keyed(
            "/v1/fees/payments",
            &f.accountant,
            "cli-payment-1",
            &json!({"studentId": student, "amount": 4_000, "method": "cash"}),
        )
        .await;
    assert_eq!(paid.status, http::StatusCode::CREATED, "{}", paid.body);
    assert_eq!(
        f.journals().await,
        1,
        "the receipt is booked, the bill is not"
    );
    let footprint = f.footprint().await;

    for words in [
        &[][..],
        &["--apply"],
        &["--workspace"],
        &["--workspace", "--apply"],
        &["--workspace", A, "--batch", "0"],
        &["--workspace", A, "--batch", "1001"],
        &["--workspace", A, "everything"],
        &["--all"],
    ] {
        let ran = run(words, Some(&f.url)).await;
        assert_eq!(ran.code, Some(2), "{words:?}: {} {}", ran.out, ran.err);
        assert!(
            ran.err.contains("usage: ledger_backfill"),
            "{words:?}: {}",
            ran.err
        );
    }
    let without_database = run(&["--workspace", A], None).await;
    assert_eq!(without_database.code, Some(2));
    assert!(without_database.err.contains("DATABASE_URL is not set"));
    assert_eq!(
        f.footprint().await,
        footprint,
        "refused invocations touch nothing"
    );

    let forecast = run(&["--workspace", A], Some(&f.url)).await;
    assert_eq!(forecast.code, Some(0), "{} {}", forecast.out, forecast.err);
    assert!(
        forecast.out.contains("forecast only: nothing is written"),
        "{}",
        forecast.out
    );
    assert!(
        forecast.out.contains("1 entries would be posted"),
        "{}",
        forecast.out
    );
    assert!(
        !forecast.out.contains('@'),
        "the line that names the database leaves the password out: {}",
        forecast.out
    );
    assert_eq!(f.footprint().await, footprint, "a forecast writes nothing");
    assert_eq!(
        f.w().count("select count(*) from ledger_account").await,
        12,
        "only the chart the receipt opened"
    );

    let missing = run(&["--workspace", "w-nobody", "--apply"], Some(&f.url)).await;
    assert_eq!(missing.code, Some(1), "{} {}", missing.out, missing.err);
    assert!(
        missing.err.contains("No such institution"),
        "{}",
        missing.err
    );

    let applied = run(&["--workspace", A, "--apply"], Some(&f.url)).await;
    assert_eq!(applied.code, Some(0), "{} {}", applied.out, applied.err);
    assert!(
        applied
            .out
            .contains("the books agree with the fee desk and the wallets"),
        "{}",
        applied.out
    );
    assert_eq!(f.journals().await, 2);
    f.the_books_agree("after the command ran").await;

    let again = run(&["--workspace", A, "--apply"], Some(&f.url)).await;
    assert_eq!(again.code, Some(0), "{} {}", again.out, again.err);
    assert_eq!(f.journals().await, 2, "once is enough");

    let other = run(
        &["--workspace", crate::finance_kit::B, "--apply"],
        Some(&f.url),
    )
    .await;
    assert_eq!(other.code, Some(0), "{} {}", other.out, other.err);
    assert_eq!(
        f.w()
            .count(&format!(
                "select count(*) from ledger_journal where workspace_id = '{}'",
                crate::finance_kit::B
            ))
            .await,
        0,
        "it works on the institution it was told to and no other"
    );
}
