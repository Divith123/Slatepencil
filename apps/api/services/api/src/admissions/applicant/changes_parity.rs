//! A/B parity: the timeline's words for an edit against the legacy `applicantChanges` and
//! `describeChanges` (`parity/gen/admissions.ts`, 400 seeded before-and-after pairs).

use serde_json::{Value, json};

use crate::admissions::{applicant::changes::describe, model::ApplicantRow};

fn text(view: &Value, name: &str) -> String {
    view[name].as_str().unwrap_or_default().to_owned()
}

fn optional(view: &Value, name: &str) -> Option<String> {
    view[name].as_str().map(str::to_owned)
}

fn row(view: &Value) -> ApplicantRow {
    ApplicantRow {
        id: "a".into(),
        first_name: text(view, "firstName"),
        last_name: text(view, "lastName"),
        gender: optional(view, "gender"),
        date_of_birth: optional(view, "dateOfBirth"),
        guardian_name: text(view, "guardianName"),
        guardian_relation: text(view, "guardianRelation"),
        phone: text(view, "phone"),
        email: text(view, "email"),
        address: text(view, "address"),
        class_id: None,
        offer_section_id: None,
        stage: "enquiry".into(),
        source: text(view, "source"),
        enquired_on: "2026-11-06".into(),
        applied_on: None,
        offered_on: None,
        closed_reason: String::new(),
        student_id: None,
        campaign: text(view, "campaign"),
        owner_id: None,
        owner_name: text(view, "ownerName"),
        contacted_on: None,
        class_name: Some(text(view, "className")),
        offer_section_name: None,
        paper_total: 0,
        paper_verified: 0,
    }
}

#[test]
fn an_edit_is_worded_as_the_legacy_worded_it() {
    parity_kit::run("admissions_changes", 0.0, |i| {
        match describe(&row(&i["before"]), &row(&i["after"])) {
            None => json!({"changes": [], "said": null}),
            Some((said, details)) => json!({"changes": details["changes"], "said": said}),
        }
    })
    .unwrap();
}
