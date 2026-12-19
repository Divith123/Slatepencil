//! The worker process.

#![forbid(unsafe_code)]

use std::{sync::Arc, time::Duration};

use integration::{
    mail::{LogMailer, Mailer, Resend},
    webhooks::Sender,
};
use jobs::{
    Settings, Worker,
    schedule::{self, Scheduler},
};
use tokio::sync::watch;
use worker::{
    config::{Config, MailDriver},
    consumers::{self, Deps, notify::messages::MessageEmailSweep},
    deliver, handlers,
    metrics::{self, Metrics},
    storage::NoBucket,
};

#[tokio::main]
async fn main() -> std::process::ExitCode {
    observability::init_tracing("worker");
    match run().await {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(error) => {
            tracing::error!(%error, "the worker stopped");
            std::process::ExitCode::FAILURE
        }
    }
}

fn mailer(config: &Config) -> Result<Arc<dyn Mailer>, Box<dyn std::error::Error>> {
    Ok(match &config.mail {
        MailDriver::Log => {
            tracing::warn!("the mail driver is `log`: no mail will be sent");
            Arc::new(LogMailer)
        }
        MailDriver::Resend { api_key, from } => {
            tracing::info!("the mail driver is `resend`");
            Arc::new(Resend::new(api_key.clone(), from.clone())?)
        }
    })
}

async fn run() -> Result<(), Box<dyn std::error::Error>> {
    let config = Config::from_env()?;
    let pool =
        persistence::connect(config.database_url.expose(), config.db_max_connections).await?;
    let sender = Sender::new(config.allow_internal_webhooks)?;
    let metrics = Arc::new(Metrics::new());
    let settings = Settings::new(config.worker_id.clone());
    tracing::warn!(
        "no object store is set up for the worker: events that delete files are set aside until one is"
    );
    let deps = Arc::new(Deps {
        pool: pool.clone(),
        mailer: mailer(&config)?,
        objects: Arc::new(NoBucket),
        web_url: config.web_url.clone(),
        seal_secret: config.seal_secret.clone(),
        max_attempts: settings.max_attempts,
        metrics: Arc::clone(&metrics),
        year: consumers::current_year,
    });

    let mut handlers = consumers::all(&deps);
    tracing::warn!(
        "the push provider is `log`: no push will be sent until APNs/FCM credentials are set up"
    );
    handlers.push(Arc::new(consumers::notify::push::PushHints::new(
        pool.clone(),
        Arc::new(integration::push::LogPush),
    )));
    handlers.push(Arc::new(handlers::FanOut::new(pool.clone())));
    let outbox = Worker::new(pool.clone(), handlers, settings);
    let stats = outbox.stats();
    let sweeps = Scheduler::new(
        pool.clone(),
        vec![Arc::new(MessageEmailSweep)],
        schedule::Settings {
            dry_run: false,
            batch: 200,
            max_batches: 5,
            spread: Duration::ZERO,
            concurrency: 1,
            timeout: Duration::from_secs(120),
        },
        Arc::clone(&metrics) as Arc<dyn schedule::Observer>,
    );

    let (stop, signal) = watch::channel(false);
    let mut tasks = tokio::task::JoinSet::new();
    tasks.spawn({
        let rx = signal.clone();
        async move { outbox.run(rx).await }
    });
    tasks.spawn({
        let rx = signal.clone();
        async move { sweeps.run(rx).await }
    });
    tasks.spawn({
        let (pool, rx, metrics) = (pool.clone(), signal.clone(), Arc::clone(&metrics));
        let secret = config.seal_secret.expose().to_owned();
        async move { deliver::deliveries(pool, sender, secret, &metrics, rx).await }
    });
    tasks.spawn(metrics::keep_fresh(
        Arc::clone(&metrics),
        pool.clone(),
        stats,
        signal.clone(),
    ));
    if let Some(address) = config.metrics_bind {
        let (metrics, rx) = (Arc::clone(&metrics), signal.clone());
        tasks.spawn(observability::endpoint::serve(
            address,
            move || metrics.render(),
            rx,
        ));
    }

    observability::shutdown().await;
    tracing::info!("shutting down: no new work will be taken");
    let _ = stop.send(true);
    while tasks.join_next().await.is_some() {}
    Ok(())
}
