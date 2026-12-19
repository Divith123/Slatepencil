//! The finance ledger end to end on a private PostgreSQL: the real router and SQL, the unprivileged
//! database role with row-level security on, sessions signed as the sign-in library signs them.
//!
//! One test drives named cases, each on its own task and database, so one failing does not hide the
//! rest. Needs the PostgreSQL binaries (`SLATEPENCIL_PG_BIN`, for example
//! `/opt/homebrew/opt/postgresql@18/bin`).

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::too_many_lines
)]

#[path = "../../kits/finance/mod.rs"]
mod finance_kit;

mod backfill;
mod books;
mod cli;
mod fixture;
mod integrations;
mod rollback;
mod routes;
mod scenario;

use persistence::testing::TempPostgres;

/// What a failed case said.
fn said(error: tokio::task::JoinError) -> String {
    match error.try_into_panic() {
        Ok(panic) => panic
            .downcast_ref::<String>()
            .cloned()
            .or_else(|| panic.downcast_ref::<&str>().map(|s| (*s).to_owned()))
            .unwrap_or_else(|| "a panic".to_owned()),
        Err(error) => error.to_string(),
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_ledger_end_to_end() {
    let server = std::sync::Arc::new(
        TempPostgres::start()
            .await
            .expect("a private PostgreSQL (set SLATEPENCIL_PG_BIN)"),
    );
    let mut failures = Vec::new();
    macro_rules! case {
        ($name:path) => {{
            let server = server.clone();
            let run = tokio::task::spawn_local(async move {
                let f = fixture::fixture(&server).await;
                $name(&f).await;
            });
            if let Err(error) = run.await {
                failures.push(format!("{}: {}", stringify!($name), said(error)));
            }
        }};
    }
    tokio::task::LocalSet::new()
        .run_until(async {
            case!(scenario::a_school_year_balances_and_agrees_with_the_fee_desk);
            case!(scenario::every_request_replayed_changes_nothing);
            case!(rollback::a_failure_after_the_business_write_keeps_nothing);
            case!(rollback::every_other_writer_rolls_back_too);
            case!(books::the_chart_opens_once_even_when_requests_race);
            case!(books::the_books_are_read_only_after_the_ledger_lock_is_held);
            case!(books::a_change_of_currency_opens_a_second_set_of_accounts);
            case!(books::edited_and_removed_charges_follow_in_the_books);
            case!(books::a_funded_charge_that_is_removed_takes_its_scholarship_with_it);
            case!(books::a_student_who_leaves_takes_their_bills_and_scholarship_with_them);
            case!(integrations::a_fee_line_charged_to_everyone_is_booked_once);
            case!(integrations::dues_read_from_a_file_are_booked_after_the_import_is_recorded);
            case!(integrations::a_big_import_and_a_big_charge_run_are_booked_in_one_request);
            case!(integrations::a_library_fine_is_billed_and_booked);
            case!(integrations::meal_plans_and_their_refunds_are_booked);
            case!(integrations::an_award_synced_to_a_bill_is_booked);
            case!(routes::the_chart_the_journal_and_the_trial_balance);
            case!(routes::who_may_read_and_who_may_write);
            case!(routes::corrections_are_made_once);
            case!(routes::another_institution_sees_nothing);
            case!(backfill::the_backfill_rebuilds_the_books_and_does_it_once);
            case!(cli::the_command_line_forecasts_by_default_and_needs_an_institution);
        })
        .await;
    assert!(
        failures.is_empty(),
        "{} failed:\n{}",
        failures.len(),
        failures.join("\n\n")
    );
}
