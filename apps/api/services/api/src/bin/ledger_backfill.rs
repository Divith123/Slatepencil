//! Brings one institution's books up to date with the fees, scholarships, pay runs and wallets that
//! existed before they were kept.
//!
//! ```text
//! DATABASE_URL=postgres://... ledger_backfill --workspace <id>            # forecast, writes nothing
//! DATABASE_URL=postgres://... ledger_backfill --workspace <id> --apply    # keep what is posted
//! ```
//!
//! It refuses to run without the institution named, and it can be run again at any time: a row the
//! books already hold is left alone.

#![forbid(unsafe_code)]

use std::process::ExitCode;

use api::ledger::entry::backfill::{Args, USAGE, database_of, run};

#[tokio::main]
async fn main() -> ExitCode {
    let args = match Args::parse(std::env::args().skip(1)) {
        Ok(args) => args,
        Err(message) => {
            eprintln!("{message}");
            return ExitCode::from(2);
        }
    };
    let Ok(url) = std::env::var("DATABASE_URL") else {
        eprintln!("DATABASE_URL is not set\n{USAGE}");
        return ExitCode::from(2);
    };
    let pool = match persistence::connect(&url, 4).await {
        Ok(pool) => pool,
        Err(error) => {
            eprintln!("cannot reach the database: {error}");
            return ExitCode::FAILURE;
        }
    };
    println!(
        "institution {} in {} ({})",
        args.workspace,
        database_of(&url),
        if args.apply {
            "applying"
        } else {
            "forecast only: nothing is written"
        }
    );
    match run(&pool, &args).await {
        Ok(report) => {
            for phase in &report.phases {
                println!(
                    "{:<26} seen {:>7}  posted {:>7}  already right {:>7}  skipped {:>5}",
                    phase.name, phase.seen, phase.posted, phase.unchanged, phase.skipped
                );
            }
            match &report.checks {
                Some(checks) if checks.agree() => {
                    println!("the books agree with the fee desk and the wallets");
                }
                Some(checks) => {
                    println!("THE BOOKS DISAGREE: {checks:?}");
                    return ExitCode::FAILURE;
                }
                None => println!(
                    "{} entries would be posted. Run again with --apply to keep them.",
                    report.posted()
                ),
            }
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("the backfill stopped: {}", error.0);
            ExitCode::FAILURE
        }
    }
}
