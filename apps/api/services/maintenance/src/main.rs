//! The maintenance process.

#![forbid(unsafe_code)]

use std::{sync::Arc, time::Duration};

use jobs::schedule::{Observer, Outcome, Scheduler, Settings};
use maintenance::{config::Config, metrics::Metrics, tasks};
use tokio::sync::watch;

#[tokio::main]
async fn main() -> std::process::ExitCode {
    observability::init_tracing("maintenance");
    match run().await {
        Ok(true) => std::process::ExitCode::SUCCESS,
        Ok(false) => std::process::ExitCode::FAILURE,
        Err(error) => {
            tracing::error!(%error, "maintenance stopped");
            std::process::ExitCode::FAILURE
        }
    }
}

/// Whether every task ran as it should.
async fn run() -> Result<bool, Box<dyn std::error::Error>> {
    let config = Config::from_env()?;
    let pool =
        persistence::connect(config.database_url.expose(), config.db_max_connections).await?;
    let metrics = Arc::new(Metrics::new());
    let all = tasks::all();
    let names: Vec<&'static str> = all.iter().map(|task| task.name()).collect();
    let scheduler = Scheduler::new(
        pool,
        all,
        Settings {
            dry_run: config.dry_run,
            batch: config.batch,
            max_batches: config.max_batches,
            spread: if config.once {
                Duration::ZERO
            } else {
                Duration::from_mins(2)
            },
            concurrency: usize::try_from(config.db_max_connections / 2)
                .unwrap_or(1)
                .max(1),
            timeout: Duration::from_mins(10),
        },
        Arc::clone(&metrics) as Arc<dyn Observer>,
    );
    if config.dry_run {
        tracing::warn!("dry run: nothing will be removed");
    }

    let (stop, signal) = watch::channel(false);
    if config.once {
        let mut healthy = true;
        for name in names {
            let outcome = scheduler.run_named(name, signal.clone()).await;
            healthy &= !matches!(outcome, Some(Outcome::Failed(_)));
        }
        return Ok(healthy);
    }
    let mut tasks = tokio::task::JoinSet::new();
    tasks.spawn({
        let rx = signal.clone();
        async move { scheduler.run(rx).await }
    });
    if let Some(address) = config.metrics_bind {
        let (metrics, rx) = (Arc::clone(&metrics), signal.clone());
        tasks.spawn(observability::endpoint::serve(
            address,
            move || metrics.render(),
            rx,
        ));
    }
    observability::shutdown().await;
    tracing::info!("shutting down: runs stop between batches");
    let _ = stop.send(true);
    while tasks.join_next().await.is_some() {}
    Ok(true)
}
