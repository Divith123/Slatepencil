//! The consumers that send mail, against a private PostgreSQL and a mail provider that can be told
//! to fail: each sends once however often its event runs, retries with a delay and then sets the
//! event aside, keeps what it has served, and never writes a secret to a log.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::too_many_lines
)]

mod support;

use std::sync::Arc;

use domain_operations::webhooks::secret_box::seal_with_nonce;
use integration::mail::{LogMailer, MailError};
use persistence::testing::TempPostgres;
use serde_json::json;
use support::{SEAL, WEB, World, capture_logs};
use worker::consumers::fingerprint;

const DATE: &str = "2026-03-04";

async fn family(w: &World) {
    w.workspace("w-b", "Other", "school").await;
    for (id, first, last) in [
        ("s1", "Asha", "Rao"),
        ("s2", "Ben", "Rao"),
        ("s3", "Cleo", "Dray"),
    ] {
        w.student("w-a", id, first, last).await;
    }
    w.student("w-b", "s4", "Dan", "Eve").await;
    w.guardian("s1", "family@example.test").await;
    w.guardian("s2", " family@example.test ").await;
    w.guardian("s3", "other@example.test").await;
    w.guardian("s3", "").await;
    w.guardian("s4", "stranger@example.test").await;
}

fn absences(ids: &[&str]) -> serde_json::Value {
    json!({"date": DATE, "studentIds": ids})
}

async fn absence_notices_go_out_once_per_address(server: &TempPostgres) {
    let w = World::new(server, 5).await;
    family(&w).await;
    let id = w
        .announce(
            "w-a",
            "attendance.absence-recorded",
            &absences(&["s1", "s2", "s3", "s4"]),
        )
        .await;
    assert_eq!(w.run().await, 1);

    assert_eq!(
        w.post.addresses(),
        ["family@example.test", "other@example.test"]
    );
    let siblings = w.post.to("family@example.test");
    assert_eq!(
        siblings.len(),
        1,
        "one notice per address, not one per child"
    );
    assert_eq!(
        siblings[0].subject,
        "Maple: Asha Rao and Ben Rao marked absent on 2026-03-04"
    );
    assert!(
        siblings[0].text.contains(
            "Maple's register marked Asha Rao and Ben Rao were absent for the whole day."
        )
    );
    assert!(siblings[0].html.contains("cid:slatepencil-wordmark"));
    assert_eq!(siblings[0].inline.len(), 2);
    assert!(
        siblings[0]
            .idempotency_key
            .as_deref()
            .unwrap()
            .starts_with(&id.to_string())
    );
    assert!(
        w.post.to("stranger@example.test").is_empty(),
        "another institution's student is never named"
    );

    let row = w.row(id).await;
    assert!(row.delivered);
    assert_eq!(row.payload["mailed"].as_array().unwrap().len(), 2);
    assert!(
        !row.payload.to_string().contains('@'),
        "the event holds no address"
    );

    w.replay(id).await;
    assert_eq!(w.run().await, 1);
    assert_eq!(w.post.count(), 2, "the same event again sends nothing");

    w.exec("update workspace set absence_alerts = false where id = 'w-a'")
        .await;
    w.announce("w-a", "attendance.absence-recorded", &absences(&["s3"]))
        .await;
    w.run().await;
    assert_eq!(w.post.count(), 2, "switched off since: nothing is sent");

    w.exec("update workspace set absence_alerts = true, type = 'university' where id = 'w-a'")
        .await;
    w.announce("w-a", "attendance.absence-recorded", &absences(&["s3"]))
        .await;
    w.run().await;
    assert!(
        w.post.to("other@example.test")[1]
            .text
            .contains("University office"),
        "in the institution's own words"
    );
}

async fn a_provider_that_is_down_is_retried_with_backoff_and_then_the_event_is_set_aside(
    server: &TempPostgres,
) {
    let w = World::new(server, 3).await;
    family(&w).await;
    let id = w
        .announce("w-a", "attendance.absence-recorded", &absences(&["s3"]))
        .await;
    w.post
        .down(MailError::Transient("Resend answered 503.".to_owned()));

    w.run().await;
    let first = w.row(id).await;
    assert_eq!(
        (first.delivered, first.dead, first.attempts),
        (false, false, 1)
    );
    assert!(first.waiting_for_a_retry, "the retry is later, not at once");
    assert!(first.error.as_deref().unwrap().contains("503"));
    assert!(!first.error.as_deref().unwrap().contains('@'));
    w.run().await;
    assert_eq!(w.row(id).await.attempts, 2);
    w.run().await;
    let last = w.row(id).await;
    assert_eq!((last.delivered, last.dead, last.attempts), (false, true, 3));
    assert_eq!(w.post.count(), 0);
    assert!(
        w.metrics
            .render()
            .contains(r#"mail_total{outcome="retry"} 3"#)
    );

    w.heal_and_redrive(id).await;
    assert_eq!(
        w.post.addresses(),
        ["other@example.test"],
        "an operator can send it again"
    );
}

async fn those_already_served_are_not_served_again_after_a_failure(server: &TempPostgres) {
    let w = World::new(server, 5).await;
    family(&w).await;
    let id = w
        .announce(
            "w-a",
            "attendance.absence-recorded",
            &absences(&["s1", "s3"]),
        )
        .await;
    w.post
        .go_down_after(1, MailError::Transient("Resend answered 429.".to_owned()));
    w.run().await;
    assert_eq!(w.post.addresses(), ["family@example.test"]);
    let row = w.row(id).await;
    assert!(!row.delivered && !row.dead);
    assert_eq!(
        row.payload["mailed"],
        json!([fingerprint("family@example.test")])
    );

    w.post.heal();
    w.run().await;
    assert_eq!(
        w.post.addresses(),
        ["family@example.test", "other@example.test"]
    );
    assert_eq!(
        w.post.to("family@example.test").len(),
        1,
        "served once across both attempts"
    );
    assert!(w.row(id).await.delivered);
}

async fn a_message_the_provider_refuses_for_good_is_not_tried_again(server: &TempPostgres) {
    let w = World::new(server, 5).await;
    family(&w).await;
    let id = w
        .announce(
            "w-a",
            "attendance.absence-recorded",
            &absences(&["s1", "s3"]),
        )
        .await;
    w.post.refuse(
        "family@example.test",
        MailError::Permanent("Resend answered 422.".to_owned()),
    );
    w.run().await;
    assert_eq!(w.post.addresses(), ["other@example.test"]);
    let row = w.row(id).await;
    assert!(row.delivered, "one bad address does not hold up the rest");
    assert_eq!(
        row.payload["refused"],
        json!([fingerprint("family@example.test")])
    );
    w.replay(id).await;
    w.run().await;
    assert_eq!(w.post.count(), 1);
    assert!(
        w.metrics
            .render()
            .contains(r#"mail_total{outcome="refused"} 1"#)
    );
}

async fn approvals_go_to_the_members_named_once_each(server: &TempPostgres) {
    let w = World::new(server, 5).await;
    w.workspace("w-b", "Other", "school").await;
    w.member("w-a", "m1", "approver.one@example.test", "admin")
        .await;
    w.member("w-a", "m2", "approver.two@example.test", "teacher")
        .await;
    w.member("w-a", "m3", "asker@example.test", "teacher").await;
    w.member("w-b", "m9", "elsewhere@example.test", "admin")
        .await;
    let waiting = json!({"caseId": "case-1", "title": "Field trip", "requester": "Asha Rao", "stepName": "Head of department",
                         "recipients": ["m1", "m2", "m9", "gone"]});
    let id = w.announce("w-a", "approval.waiting", &waiting).await;
    w.run().await;
    assert_eq!(
        w.post.addresses(),
        ["approver.one@example.test", "approver.two@example.test"]
    );
    let mail = &w.post.to("approver.one@example.test")[0];
    assert_eq!(mail.subject, "Maple: approval needed: Field trip");
    assert!(
        mail.text
            .contains("Asha Rao asked for approval of \u{201c}Field trip\u{201d} at Maple.")
    );
    assert!(mail.text.contains(&format!("{WEB}/approvals/case-1")));
    assert!(mail.text.contains("\u{201c}Head of department\u{201d}"));

    w.replay(id).await;
    w.run().await;
    assert_eq!(w.post.count(), 2, "again changes nothing");

    let decided = json!({"caseId": "case-1", "title": "Field trip", "requester": "Asha Rao", "stepName": "", "recipients": ["m3"]});
    w.announce("w-a", "approval.approved", &decided).await;
    w.announce("w-a", "approval.rejected", &decided).await;
    w.announce("w-a", "approval.escalated", &waiting).await;
    w.run().await;
    let told: Vec<String> = w
        .post
        .to("asker@example.test")
        .into_iter()
        .map(|m| m.subject)
        .collect();
    assert!(
        told.contains(&"Maple: approved: Field trip".to_owned()),
        "{told:?}"
    );
    assert!(
        told.contains(&"Maple: rejected: Field trip".to_owned()),
        "{told:?}"
    );
    assert_eq!(
        w.post
            .to("approver.one@example.test")
            .last()
            .unwrap()
            .subject,
        "Maple: escalated to you: Field trip"
    );
}

async fn notice_reminders_point_families_to_the_portal_and_staff_to_the_notice(
    server: &TempPostgres,
) {
    let w = World::new(server, 5).await;
    w.workspace("w-b", "Other", "school").await;
    w.member("w-a", "t1", "teacher@example.test", "teacher")
        .await;
    w.member("w-a", "p1", "parent@example.test", "guardian")
        .await;
    w.member("w-b", "x1", "outsider@example.test", "guardian")
        .await;
    let payload = json!({"noticeId": "n1", "title": "Sports day", "recipients": [
        {"userId": "u-t1", "kind": "staff"}, {"userId": "u-p1", "kind": "family"}, {"userId": "u-x1", "kind": "family"}]});
    let id = w.announce("w-a", "notice.reminded", &payload).await;
    w.run().await;
    assert_eq!(
        w.post.addresses(),
        ["parent@example.test", "teacher@example.test"]
    );
    let parent = &w.post.to("parent@example.test")[0];
    assert_eq!(parent.subject, "Maple asks you to confirm: Sports day");
    assert!(parent.text.contains(&format!("{WEB}/portal/notices")));
    assert!(
        w.post.to("teacher@example.test")[0]
            .text
            .contains(&format!("{WEB}/notices?open=n1"))
    );
    w.replay(id).await;
    w.run().await;
    assert_eq!(w.post.count(), 2);
}

async fn a_stopped_webhook_tells_its_owner_then_its_maker_then_the_team(server: &TempPostgres) {
    let w = World::new(server, 5).await;
    w.member("w-a", "own", "owner@example.test", "owner").await;
    w.member("w-a", "adm", "admin@example.test", "admin").await;
    w.member("w-a", "mk", "maker@example.test", "teacher").await;
    let hook = |id: &'static str, owner: &'static str, maker: &'static str| {
        let sql = format!(
            "insert into integration_webhook (id, workspace_id, name, url, events, secret, secret_hint, owner_id, created_by_id)
             values ('{id}', 'w-a', 'Hook {id}', 'http://127.0.0.1:1/x', '[]', 's', 'h', {owner}, {maker})"
        );
        async move { sql }
    };
    for (id, owner, maker) in [
        ("h1", "'adm'", "'mk'"),
        ("h2", "null", "'mk'"),
        ("h3", "null", "null"),
    ] {
        w.exec(&hook(id, owner, maker).await).await;
    }
    for id in ["h1", "h2", "h3"] {
        w.announce("w-a", "webhook.paused", &json!({"webhookId": id, "name": "Accounts", "reason": "The last 10 attempts all failed."}))
            .await;
        w.run().await;
    }
    let about = |address: &str| -> Vec<bool> {
        ["h1", "h2", "h3"]
            .iter()
            .map(|id| {
                let link = format!("{WEB}/settings/integrations/webhooks/{id}");
                w.post.to(address).iter().any(|m| m.text.contains(&link))
            })
            .collect()
    };
    assert_eq!(
        about("admin@example.test"),
        [true, false, true],
        "the owner of h1, and on the team of h3"
    );
    assert_eq!(
        about("maker@example.test"),
        [false, true, false],
        "the maker of h2, which has no owner"
    );
    assert_eq!(
        about("owner@example.test"),
        [false, false, true],
        "on the team of h3, which has neither"
    );
    assert_eq!(w.post.count(), 4);
    let mail = &w.post.to("maker@example.test")[0];
    assert_eq!(
        mail.subject,
        "Maple: the webhook \u{201c}Accounts\u{201d} was stopped"
    );
    assert!(mail.text.contains("The last 10 attempts all failed."));
    assert!(
        mail.text
            .contains(&format!("{WEB}/settings/integrations/webhooks/h2"))
    );
}

async fn an_invitation_is_mailed_once_and_its_token_is_forgotten(
    server: &TempPostgres,
    logs: &support::Logs,
) {
    let w = World::new(server, 3).await;
    let invite = json!({"email": "new@example.test", "role": "teacher", "roleLabel": "Teacher", "inviterName": "Asha Rao",
                        "token": "TOKEN-ABC-123", "expiresInDays": 7});
    let id = w.announce("w-a", "invitation.issued", &invite).await;
    w.run().await;
    let mail = &w.post.to("new@example.test")[0];
    assert!(mail.text.contains(&format!("{WEB}/invite/TOKEN-ABC-123")));
    assert!(mail.subject.contains("Asha Rao"), "{}", mail.subject);
    let row = w.row(id).await;
    assert!(row.delivered);
    assert!(
        !row.payload.to_string().contains("TOKEN-ABC-123"),
        "the token is gone from the event"
    );
    assert_eq!(
        row.payload["mailed"],
        json!([fingerprint("new@example.test")])
    );
    w.replay(id).await;
    w.run().await;
    assert_eq!(w.post.count(), 1, "the same event again sends nothing");

    let parent = json!({"email": "mum@example.test", "role": "guardian", "inviterName": "Asha", "token": "TOKEN-PARENT", "expiresInDays": 7});
    w.announce("w-a", "invitation.issued", &parent).await;
    w.run().await;
    assert!(
        w.post.to("mum@example.test")[0]
            .text
            .contains("portal for parents")
    );

    let sealed = seal_with_nonce("SEALED-TOKEN-XYZ", SEAL, &[7; 12]).unwrap();
    let sent = json!({"email": "sealed@example.test", "role": "accountant", "inviterName": "Ben", "sealedToken": sealed, "expiresInDays": 7});
    let id = w.announce("w-a", "invitation.sent", &sent).await;
    w.run().await;
    assert!(
        w.post.to("sealed@example.test")[0]
            .text
            .contains(&format!("{WEB}/invite/SEALED-TOKEN-XYZ"))
    );
    assert!(
        !w.row(id).await.payload.to_string().contains(&sealed),
        "the sealed token is gone too"
    );

    let strangers = seal_with_nonce(
        "OTHER-TOKEN",
        "another-server-secret-of-32-chars!!",
        &[7; 12],
    )
    .unwrap();
    let wrong = json!({"email": "wrong@example.test", "role": "teacher", "inviterName": "Ben", "sealedToken": strangers, "expiresInDays": 7});
    let id = w.announce("w-a", "invitation.sent", &wrong).await;
    w.run().await;
    let row = w.row(id).await;
    assert!(row.dead && w.post.to("wrong@example.test").is_empty());
    assert_eq!(
        row.payload["sealedToken"],
        json!(strangers),
        "kept sealed, so it can be sent once the secret is right"
    );

    let unreadable = json!({"email": "x@example.test", "token": "TOKEN-UNREADABLE", "role": "teacher", "expiresInDays": "seven"});
    let id = w.announce("w-a", "invitation.issued", &unreadable).await;
    w.run().await;
    let row = w.row(id).await;
    assert!(row.dead);
    assert!(!row.payload.to_string().contains("TOKEN-UNREADABLE"));

    for secret in [
        "TOKEN-ABC-123",
        "TOKEN-PARENT",
        "SEALED-TOKEN-XYZ",
        "OTHER-TOKEN",
        "TOKEN-UNREADABLE",
    ] {
        assert!(!logs.text().contains(secret), "{secret} reached a log");
    }
}

async fn the_log_driver_writes_no_address_subject_or_link(
    server: &TempPostgres,
    logs: &support::Logs,
) {
    let w = World::build(server, 3, Some(Arc::new(LogMailer)), None).await;
    let invite = json!({"email": "new.person@example.test", "role": "teacher", "roleLabel": "Teacher",
                        "inviterName": "Inviter Iris", "token": "TOKEN-LOGGED", "expiresInDays": 7});
    let id = w.announce("w-a", "invitation.issued", &invite).await;
    w.run().await;
    assert!(
        w.row(id).await.delivered,
        "the log driver takes the message"
    );
    let text = logs.text();
    assert!(text.contains("n***@example.test"), "{text}");
    for hidden in [
        "new.person",
        "TOKEN-LOGGED",
        "Inviter Iris",
        "invite/",
        "Maple",
    ] {
        assert!(!text.contains(hidden), "{hidden} reached the log");
    }
}

async fn an_invitation_that_cannot_be_sent_does_not_keep_its_token(server: &TempPostgres) {
    let w = World::new(server, 3).await;
    let invite = |email: &str, token: &str| json!({"email": email, "role": "teacher", "roleLabel": "Teacher", "inviterName": "A", "token": token, "expiresInDays": 7});
    w.post
        .down(MailError::Transient("Resend answered 500.".to_owned()));
    let id = w
        .announce(
            "w-a",
            "invitation.issued",
            &invite("down@example.test", "TOKEN-KEEP"),
        )
        .await;
    for attempt in 1..=2 {
        w.run().await;
        let row = w.row(id).await;
        assert_eq!((row.attempts, row.dead), (attempt, false));
        assert_eq!(
            row.payload["token"], "TOKEN-KEEP",
            "while it can be retried the token is needed"
        );
    }
    w.run().await;
    let row = w.row(id).await;
    assert!(row.dead);
    assert!(
        row.payload.get("token").is_none(),
        "on the last attempt it is removed"
    );
    assert!(!row.error.unwrap().contains("TOKEN-KEEP"));

    w.post.heal();
    w.post.refuse(
        "bad@example.test",
        MailError::Permanent("Resend answered 422.".to_owned()),
    );
    let id = w
        .announce(
            "w-a",
            "invitation.issued",
            &invite("bad@example.test", "TOKEN-REFUSED"),
        )
        .await;
    w.run().await;
    let row = w.row(id).await;
    assert!(
        row.dead && row.attempts == 1,
        "a refusal for good is not retried"
    );
    assert!(row.payload.get("token").is_none());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn mail_consumers() {
    let logs = capture_logs();
    let server = TempPostgres::start()
        .await
        .expect("start the throwaway PostgreSQL");
    absence_notices_go_out_once_per_address(&server).await;
    a_provider_that_is_down_is_retried_with_backoff_and_then_the_event_is_set_aside(&server).await;
    those_already_served_are_not_served_again_after_a_failure(&server).await;
    a_message_the_provider_refuses_for_good_is_not_tried_again(&server).await;
    approvals_go_to_the_members_named_once_each(&server).await;
    notice_reminders_point_families_to_the_portal_and_staff_to_the_notice(&server).await;
    a_stopped_webhook_tells_its_owner_then_its_maker_then_the_team(&server).await;
    an_invitation_is_mailed_once_and_its_token_is_forgotten(&server, &logs).await;
    the_log_driver_writes_no_address_subject_or_link(&server, &logs).await;
    an_invitation_that_cannot_be_sent_does_not_keep_its_token(&server).await;
}
