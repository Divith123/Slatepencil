//! The consumers that do not send mail from an event's own list: the mail that tells a parent a
//! message is waiting (and the sweep that announces it), the removal of files, and the ledger
//! count.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::too_many_lines
)]

mod support;

use std::{sync::Arc, time::Duration};

use integration::mail::MailError;
use jobs::schedule::{NoMetrics, Outcome, Scheduler, Settings};
use persistence::testing::TempPostgres;
use serde_json::json;
use support::{WEB, World};
use tokio::sync::watch;
use worker::{
    consumers::notify::messages::MessageEmailSweep,
    storage::{DeleteError, NoBucket},
};

fn sweeper(w: &World, dry_run: bool) -> Scheduler {
    Scheduler::new(
        w.pool.clone(),
        vec![Arc::new(MessageEmailSweep)],
        Settings {
            dry_run,
            batch: 2,
            max_batches: 3,
            spread: Duration::ZERO,
            concurrency: 1,
            timeout: Duration::from_secs(30),
        },
        Arc::new(NoMetrics),
    )
}

async fn sweep(w: &World, dry_run: bool) -> u64 {
    match sweeper(w, dry_run)
        .run_named("message-email-sweep", watch::channel(false).1)
        .await
    {
        Some(Outcome::Ran { report, .. }) => report.rows,
        other => unreachable!("expected a run, got {other:?}"),
    }
}

/// A conversation about `s1` in `w-a`, with `parents` (`(user, address)`) each owed an email.
async fn message(
    w: &World,
    conversation: &str,
    message: &str,
    urgent: bool,
    parents: &[(&str, &str)],
) {
    w.exec(&format!(
        "insert into conversation (id, workspace_id, student_id, subject, started_by, last_side)
         values ('{conversation}', 'w-a', 's1', 'Trip', 'staff', 'staff') on conflict do nothing"
    ))
    .await;
    w.exec(&format!(
        "insert into conversation_message (id, conversation_id, side, author_user_id, body, urgent)
         values ('{message}', '{conversation}', 'staff', 'founder-w-a', 'Hello', {urgent})"
    ))
    .await;
    for (user, address) in parents {
        w.user(user, address).await;
        for channel in ["app", "email"] {
            let accepted = if channel == "app" { "now()" } else { "null" };
            w.exec(&format!(
                "insert into message_delivery (id, message_id, recipient_user_id, recipient_name, channel, sent_at, accepted_at)
                 values ('{message}-{user}-{channel}', '{message}', '{user}', 'Parent', '{channel}', now(), {accepted})"
            ))
            .await;
        }
    }
}

async fn emails(w: &World, message: &str) -> Vec<(String, bool, bool, String, String)> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select recipient_user_id, accepted_at is not null, failed_at is not null, provider_id, failure
           from message_delivery where message_id = '{message}' and channel = 'email' order by recipient_user_id"
    )))
    .fetch_all(&w.pool)
    .await
    .unwrap()
}

async fn announced(w: &World) -> i64 {
    w.count("select count(*) from outbox_event where topic = 'message.email'")
        .await
}

async fn waiting_mail_is_announced_once_and_sent_once(server: &TempPostgres) {
    let w = World::new(server, 3).await;
    w.student("w-a", "s1", "Asha", "Rao").await;
    message(
        &w,
        "c1",
        "m1",
        true,
        &[
            ("p1", "p1@example.test"),
            ("p2", "p2@example.test"),
            ("p3", ""),
        ],
    )
    .await;

    assert_eq!(sweep(&w, true).await, 1, "a dry run counts");
    assert_eq!(announced(&w).await, 0, "and announces nothing");
    assert_eq!(sweep(&w, false).await, 1);
    assert_eq!(
        sweep(&w, false).await,
        0,
        "a message already announced is not announced again"
    );
    assert_eq!(announced(&w).await, 1);

    assert_eq!(w.run().await, 1);
    let rows = emails(&w, "m1").await;
    assert_eq!(rows[0].0, "p1");
    assert_eq!(
        (rows[0].1, rows[0].2),
        (true, false),
        "taken by the provider"
    );
    assert!(rows[0].3.starts_with("test-"), "with the provider's id");
    assert_eq!((rows[1].1, rows[1].2), (true, false));
    assert_eq!(
        (rows[2].1, rows[2].2),
        (false, true),
        "no address, so it failed"
    );
    assert_eq!(rows[2].4, "The recipient has no email address.");
    assert_eq!(w.post.addresses(), ["p1@example.test", "p2@example.test"]);
    let mail = &w.post.messages()[0];
    assert_eq!(
        mail.subject,
        "Urgent: Maple sent you a message about Asha Rao"
    );
    assert!(mail.text.contains(&format!("{WEB}/portal/messages/c1")));
    assert!(
        !mail.text.contains("Hello"),
        "the message itself never travels by mail"
    );
    assert_eq!(
        w.count("select count(*) from message_delivery where channel = 'app' and accepted_at is not null").await,
        3,
        "the portal rows are not touched"
    );

    assert_eq!(sweep(&w, false).await, 0, "nothing waits any more");
    w.exec("update outbox_event set delivered_at = null, available_at = now() where topic = 'message.email'").await;
    w.run().await;
    assert_eq!(
        w.post.count(),
        2,
        "the same announcement again sends nothing"
    );
}

async fn mail_that_cannot_be_sent_ends_as_failed_rows_with_the_reason(server: &TempPostgres) {
    let w = World::new(server, 3).await;
    w.student("w-a", "s1", "Asha", "Rao").await;
    message(
        &w,
        "c1",
        "m1",
        false,
        &[("p1", "p1@example.test"), ("p2", "p2@example.test")],
    )
    .await;
    w.post
        .down(MailError::Transient("Resend answered 503.".to_owned()));
    sweep(&w, false).await;

    for _ in 0..2 {
        w.run().await;
        assert!(
            emails(&w, "m1").await.iter().all(|r| !r.1 && !r.2),
            "still waiting while it can be retried"
        );
    }
    assert_eq!(
        w.count("select attempts::bigint from outbox_event where topic = 'message.email'")
            .await,
        2
    );
    w.run().await;
    let rows = emails(&w, "m1").await;
    assert!(
        rows.iter().all(|r| !r.1 && r.2),
        "on the last attempt they are written down as failed"
    );
    assert!(rows.iter().all(|r| r.4 == "Resend answered 503."));
    assert_eq!(
        w.count("select count(*) from outbox_event where topic = 'message.email' and delivered_at is not null").await,
        1,
        "and the announcement is finished"
    );
    assert_eq!(
        sweep(&w, false).await,
        0,
        "a failed row is final, as in the legacy"
    );

    w.post.heal();
    message(
        &w,
        "c1",
        "m2",
        false,
        &[("p1", "p1@example.test"), ("p2", "p2@example.test")],
    )
    .await;
    w.post.refuse(
        "p2@example.test",
        MailError::Permanent(format!("Resend answered 422: {}", "x".repeat(400))),
    );
    sweep(&w, false).await;
    w.run().await;
    let rows = emails(&w, "m2").await;
    assert_eq!((rows[0].1, rows[0].2), (true, false));
    assert_eq!(
        (rows[1].1, rows[1].2),
        (false, true),
        "a refusal for good fails at once"
    );
    assert_eq!(
        rows[1].4.chars().count(),
        300,
        "the reason is cut as the legacy cut it"
    );
}

async fn a_message_that_keeps_failing_is_not_announced_every_few_seconds(server: &TempPostgres) {
    let w = World::new(server, 3).await;
    w.student("w-a", "s1", "Asha", "Rao").await;
    message(&w, "c1", "m1", false, &[("p1", "p1@example.test")]).await;
    sweep(&w, false).await;
    w.exec("update outbox_event set dead_at = now(), last_error = 'unreadable' where topic = 'message.email'").await;
    assert_eq!(
        sweep(&w, false).await,
        0,
        "an announcement set aside lately is left alone for a while"
    );
    w.exec("update outbox_event set dead_at = now() - interval '2 hours'")
        .await;
    assert_eq!(sweep(&w, false).await, 1, "and announced anew after it");

    for id in ["m3", "m4", "m5"] {
        message(&w, "c1", id, false, &[("p1", "p1@example.test")]).await;
    }
    assert_eq!(
        sweep(&w, false).await,
        3,
        "m1 is already announced and takes none of the room"
    );
    for id in ["m6", "m7", "m8", "m9", "m10", "m11", "m12"] {
        message(&w, "c1", id, false, &[("p1", "p1@example.test")]).await;
    }
    assert_eq!(
        sweep(&w, false).await,
        6,
        "bounded: two announcements a statement, three statements a run"
    );
    assert_eq!(sweep(&w, false).await, 1, "the rest waits for the next run");
}

async fn another_institutions_message_is_never_mailed(server: &TempPostgres) {
    let w = World::new(server, 3).await;
    w.workspace("w-b", "Other", "school").await;
    w.student("w-a", "s1", "Asha", "Rao").await;
    message(&w, "c1", "m1", false, &[("p1", "p1@example.test")]).await;
    w.announce("w-b", "message.email", &json!({"messageId": "m1"}))
        .await;
    w.run().await;
    assert_eq!(
        w.post.count(),
        0,
        "an event of w-b cannot make w-a's mail go out"
    );
    assert!(!emails(&w, "m1").await[0].1);
}

async fn files_are_removed_from_the_institutions_own_folder_only(server: &TempPostgres) {
    let w = World::new(server, 3).await;
    let keys = json!({"keys": [
        "workspaces/w-a/records/student/s1/u1-report.pdf",
        "workspaces/w-b/records/student/s9/u2-report.pdf",
        "workspaces/w-a/../w-b/records/x",
        "avatars/p.png"]});
    let id = w.announce("w-a", "storage.objects.delete", &keys).await;
    w.run().await;
    assert_eq!(
        *w.bucket.deleted.lock().unwrap(),
        ["workspaces/w-a/records/student/s1/u1-report.pdf"]
    );
    assert!(w.row(id).await.delivered);
    w.replay(id).await;
    w.run().await;
    assert_eq!(
        w.bucket.deleted.lock().unwrap().len(),
        2,
        "again is harmless: the bucket is told the same key"
    );

    w.bucket
        .failures
        .lock()
        .unwrap()
        .push_back(DeleteError::Transient("bucket busy".to_owned()));
    let id = w
        .announce(
            "w-a",
            "storage.objects.delete",
            &json!({"keys": ["workspaces/w-a/records/staff/t1/u3-id.png"]}),
        )
        .await;
    w.run().await;
    let row = w.row(id).await;
    assert_eq!((row.delivered, row.dead, row.attempts), (false, false, 1));
    w.run().await;
    assert!(w.row(id).await.delivered, "retried once the bucket answers");
    assert!(
        w.metrics
            .render()
            .contains("storage_objects_deleted_total 3")
    );
}

async fn without_a_bucket_the_event_is_kept_for_an_operator(server: &TempPostgres) {
    let w = World::build(server, 3, None, Some(Arc::new(NoBucket))).await;
    let keys = json!({"keys": ["workspaces/w-a/records/student/s1/u1-report.pdf"]});
    let id = w.announce("w-a", "storage.objects.delete", &keys).await;
    w.run().await;
    let row = w.row(id).await;
    assert!(
        row.dead && !row.delivered && row.attempts == 1,
        "a permanent failure is not retried"
    );
    assert!(row.error.unwrap().contains("no object store is configured"));
    assert_eq!(
        row.payload, keys,
        "the keys are kept so the files can be removed later"
    );
}

async fn posted_journals_are_counted_and_nothing_else_happens(server: &TempPostgres) {
    let w = World::new(server, 3).await;
    let payload = json!({"journalId": "j1", "amount": 5000});
    let id = w.announce("w-a", "ledger.posted", &payload).await;
    w.announce("w-a", "ledger.posted", &payload).await;
    assert_eq!(w.run().await, 2);
    let row = w.row(id).await;
    assert!(row.delivered);
    assert_eq!(row.payload, payload, "the event is left as it was");
    assert!(
        w.metrics
            .render()
            .contains("ledger_journals_posted_total 2")
    );
    assert_eq!(w.post.count(), 0);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_other_consumers() {
    let server = TempPostgres::start()
        .await
        .expect("start the throwaway PostgreSQL");
    waiting_mail_is_announced_once_and_sent_once(&server).await;
    mail_that_cannot_be_sent_ends_as_failed_rows_with_the_reason(&server).await;
    a_message_that_keeps_failing_is_not_announced_every_few_seconds(&server).await;
    another_institutions_message_is_never_mailed(&server).await;
    files_are_removed_from_the_institutions_own_folder_only(&server).await;
    without_a_bucket_the_event_is_kept_for_an_operator(&server).await;
    posted_journals_are_counted_and_nothing_else_happens(&server).await;
}
