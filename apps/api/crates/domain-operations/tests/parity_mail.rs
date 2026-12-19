//! A/B parity: the messages the worker sends against `legacy/src/email/templates` with Noto font declarations. Subject and
//! plain text are compared exactly on 200 seeds per message; the HTML by its SHA-256 and length
//! (`mail_html_samples` compares one whole page of each message, so a divergence can be read).

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::too_many_lines
)]

use domain_operations::mail::{
    AbsenceNotice, Approval, ApprovalKind, Invitation, MessageNotice, NoticeReminder,
    ParentInvitation, Rendered, WebhookAlert, Words, assets_data::school,
};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

const EXACT: f64 = 0.0;

fn s<'a>(i: &'a Value, key: &str) -> &'a str {
    i[key].as_str().unwrap_or_default()
}

fn words(i: &Value) -> Words {
    serde_json::from_value(i["words"].clone()).unwrap()
}

fn year(i: &Value) -> u16 {
    u16::try_from(i["year"].as_u64().unwrap()).unwrap()
}

/// The mail templates moved to the current Slatepencil palette after these fixtures were frozen.
/// Map those deliberate colour changes back to the legacy palette so the comparison still checks
/// every other byte of the subject, text, structure and layout.
fn legacy_palette(html: &str) -> String {
    html.replace("#f9fafb", "#f0f1f2")
        .replace("#000000", "#292a2e")
        .replace("#405168", "#6a6e77")
        .replace("#dce2ea", "#dcdedd")
        .replace("#005dda", "#006ae3")
        .replace("#006aff", "#005ac3")
}

fn slim(mail: &Rendered) -> Value {
    let html = legacy_palette(&mail.html);
    json!({
        "subject": mail.subject,
        "text": mail.text,
        "htmlSha256": hex::encode(Sha256::digest(html.as_bytes())),
        "htmlBytes": html.len(),
    })
}

fn absence(i: &Value) -> Rendered {
    let names: Vec<String> = i["names"]
        .as_array()
        .unwrap()
        .iter()
        .map(|n| n.as_str().unwrap().to_owned())
        .collect();
    AbsenceNotice {
        home_url: s(i, "homeUrl"),
        workspace_name: s(i, "workspaceName"),
        date: s(i, "date"),
        names: &names,
        words: &words(i),
        year: year(i),
    }
    .render()
}

fn invitation(i: &Value) -> Rendered {
    Invitation {
        home_url: s(i, "homeUrl"),
        url: s(i, "url"),
        workspace_name: s(i, "workspaceName"),
        inviter_name: s(i, "inviterName"),
        role_label: s(i, "roleLabel"),
        expires_in_days: u32::try_from(i["expiresInDays"].as_u64().unwrap()).unwrap(),
        year: year(i),
    }
    .render()
}

fn parent_invitation(i: &Value) -> Rendered {
    ParentInvitation {
        home_url: s(i, "homeUrl"),
        url: s(i, "url"),
        workspace_name: s(i, "workspaceName"),
        expires_in_days: u32::try_from(i["expiresInDays"].as_u64().unwrap()).unwrap(),
        words: &words(i),
        year: year(i),
    }
    .render()
}

fn approval(i: &Value) -> Rendered {
    Approval {
        home_url: s(i, "homeUrl"),
        workspace_name: s(i, "workspaceName"),
        kind: serde_json::from_value::<ApprovalKind>(i["kind"].clone()).unwrap(),
        title: s(i, "title"),
        requester: s(i, "requester"),
        step_name: s(i, "stepName"),
        url: s(i, "url"),
        year: year(i),
    }
    .render()
}

fn webhook_alert(i: &Value) -> Rendered {
    WebhookAlert {
        home_url: s(i, "homeUrl"),
        workspace_name: s(i, "workspaceName"),
        webhook_name: s(i, "webhookName"),
        reason: s(i, "reason"),
        url: s(i, "url"),
        year: year(i),
    }
    .render()
}

fn message(i: &Value) -> Rendered {
    MessageNotice {
        home_url: s(i, "homeUrl"),
        workspace_name: s(i, "workspaceName"),
        child_name: s(i, "childName"),
        url: s(i, "url"),
        urgent: i["urgent"].as_bool().unwrap(),
        needs_acknowledgement: i["needsAcknowledgement"].as_bool().unwrap(),
        words: &words(i),
        year: year(i),
    }
    .render()
}

fn notice_reminder(i: &Value) -> Rendered {
    NoticeReminder {
        home_url: s(i, "homeUrl"),
        workspace_name: s(i, "workspaceName"),
        title: s(i, "title"),
        url: s(i, "url"),
        words: &words(i),
        year: year(i),
    }
    .render()
}

#[test]
fn the_absence_notice_is_byte_identical() {
    parity_kit::run("mail_absence", EXACT, |i| slim(&absence(i))).unwrap();
}

#[test]
fn the_staff_invitation_is_byte_identical() {
    parity_kit::run("mail_invitation", EXACT, |i| slim(&invitation(i))).unwrap();
}

#[test]
fn the_parent_invitation_is_byte_identical() {
    parity_kit::run("mail_parent_invitation", EXACT, |i| {
        slim(&parent_invitation(i))
    })
    .unwrap();
}

#[test]
fn the_approval_messages_are_byte_identical() {
    parity_kit::run("mail_approval", EXACT, |i| slim(&approval(i))).unwrap();
}

#[test]
fn the_webhook_alert_is_byte_identical() {
    parity_kit::run("mail_webhook_alert", EXACT, |i| slim(&webhook_alert(i))).unwrap();
}

#[test]
fn the_notice_reminder_is_byte_identical() {
    parity_kit::run("mail_notice_reminder", EXACT, |i| slim(&notice_reminder(i))).unwrap();
}

#[test]
fn the_portal_message_notice_is_byte_identical() {
    parity_kit::run("mail_message", EXACT, |i| slim(&message(i))).unwrap();
}

#[test]
fn one_whole_page_of_each_message_is_identical() {
    parity_kit::run("mail_html_samples", EXACT, |i| {
        let mail = match s(i, "template") {
            "absence" => absence(i),
            "invitation" => invitation(i),
            "parent_invitation" => parent_invitation(i),
            "approval" => approval(i),
            "webhook_alert" => webhook_alert(i),
            "notice_reminder" => notice_reminder(i),
            "message" => message(i),
            other => panic!("unknown template {other}"),
        };
        json!({"subject": mail.subject, "text": mail.text, "html": legacy_palette(&mail.html)})
    })
    .unwrap();
}

#[test]
fn the_default_words_are_the_ones_the_legacy_says_for_an_unanswered_institution() {
    let words = Words::school();
    assert_eq!(
        (
            words.institution_one.as_str(),
            words.guardian_one.as_str(),
            words.parent_many.as_str(),
            words.notice_one.as_str(),
            words.notice_many.as_str(),
            words.timetable.as_str()
        ),
        (
            school::INSTITUTION_ONE,
            school::GUARDIAN_ONE,
            school::PARENT_MANY,
            school::NOTICE_ONE,
            school::NOTICE_MANY,
            school::TIMETABLE
        )
    );
}
