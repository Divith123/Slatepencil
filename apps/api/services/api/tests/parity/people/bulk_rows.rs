//! A/B parity: the spreadsheet imports' row readers and planners against the legacy TypeScript,
//! which `parity/gen/bulk-rows.ts` ran on seeded rows (blanks, over-long text, braces, numbers
//! where text is expected, dates in every form, lines that are not lines).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)]

use std::collections::{HashMap, HashSet};

use api::bulk::{StoredClass, class_row, merge_classes, plan_classes};
use authz::roles::{DEFAULT_ROLE, ROLES};
use domain_academic::classes::{MatchableClass, Matched, match_class};
use domain_operations::bulk::{
    ClassFind, HeldAdult, InviteRole, RowProblem, StoredApplicant, applicant_row, book_row,
    due_row, fee_row, guardian_row, invite_row, plan_applicants, plan_dues, plan_fees,
    plan_guardians, plan_invites, refuse_repeats, student_row, subject_row, transport_row,
};
use serde::Serialize;
use serde_json::{Value, json};

const EXACT: f64 = 0.0;

fn read<T: Serialize>(result: Result<T, RowProblem>) -> Value {
    match result {
        Ok(row) => json!({"ok": true, "row": row}),
        Err(p) => json!({"ok": false, "line": p.line, "message": p.message}),
    }
}

fn index(i: &Value) -> usize {
    usize::try_from(i["index"].as_u64().unwrap()).unwrap()
}

fn year(i: &Value) -> i64 {
    i["year"].as_i64().unwrap()
}

fn text(i: &Value, key: &str) -> String {
    i[key].as_str().unwrap().to_owned()
}

#[test]
fn subject_rows_are_read_like_the_legacy() {
    parity_kit::run("bulk_subject_row", EXACT, |i| {
        read(subject_row(&i["raw"], index(i)))
    })
    .unwrap();
}

#[test]
fn book_rows_are_read_like_the_legacy() {
    parity_kit::run("bulk_book_row", EXACT, |i| {
        read(book_row(&i["raw"], index(i)))
    })
    .unwrap();
}

#[test]
fn transport_rows_are_read_like_the_legacy() {
    parity_kit::run("bulk_transport_row", EXACT, |i| {
        read(transport_row(&i["raw"], index(i)))
    })
    .unwrap();
}

#[test]
fn guardian_rows_are_read_like_the_legacy() {
    parity_kit::run("bulk_guardian_row", EXACT, |i| {
        read(guardian_row(&i["raw"], index(i)))
    })
    .unwrap();
}

#[test]
fn applicant_rows_are_read_like_the_legacy() {
    parity_kit::run("bulk_applicant_row", EXACT, |i| {
        read(applicant_row(&i["raw"], index(i), year(i)))
    })
    .unwrap();
}

#[test]
fn fee_rows_are_read_like_the_legacy() {
    parity_kit::run("bulk_fee_row", EXACT, |i| {
        read(fee_row(&i["raw"], index(i), &text(i, "currency"), year(i)))
    })
    .unwrap();
}

#[test]
fn due_rows_are_read_like_the_legacy() {
    parity_kit::run("bulk_due_row", EXACT, |i| {
        read(due_row(&i["raw"], index(i), &text(i, "currency"), year(i)))
    })
    .unwrap();
}

#[test]
fn student_rows_are_read_like_the_legacy() {
    parity_kit::run("bulk_student_row", EXACT, |i| {
        read(student_row(&i["raw"], index(i), year(i)))
    })
    .unwrap();
}

#[test]
fn class_rows_are_read_like_the_legacy() {
    parity_kit::run("bulk_class_row", EXACT, |i| {
        read(class_row(&i["raw"], index(i)))
    })
    .unwrap();
}

fn assignable() -> Vec<InviteRole<'static>> {
    ROLES
        .iter()
        .filter(|r| r.assignable)
        .map(|r| InviteRole {
            id: r.id,
            label: r.label,
        })
        .collect()
}

#[test]
fn invite_rows_are_read_like_the_legacy() {
    let roles = assignable();
    parity_kit::run("bulk_invite_row", EXACT, |i| {
        // The generator ran the legacy against its own role table; this is the same table.
        let legacy: Vec<(&str, &str)> = i["roles"]
            .as_array()
            .unwrap()
            .iter()
            .map(|r| (r["id"].as_str().unwrap(), r["label"].as_str().unwrap()))
            .collect();
        assert_eq!(legacy.len(), roles.len());
        read(invite_row(&i["raw"], index(i), &roles, DEFAULT_ROLE))
    })
    .unwrap();
}

#[derive(Clone)]
struct Named {
    id: String,
    name: String,
}

impl MatchableClass for Named {
    fn name(&self) -> &str {
        &self.name
    }
}

fn classes_of(i: &Value) -> Vec<Named> {
    i["classes"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| Named {
            id: text(c, "id"),
            name: text(c, "name"),
        })
        .collect()
}

fn finder(classes: &[Named]) -> impl Fn(&str) -> ClassFind + '_ {
    move |name| match match_class(name, classes) {
        Matched::One(c) => ClassFind::One(c.id.clone()),
        Matched::None { ambiguous: true } => ClassFind::Ambiguous,
        Matched::None { ambiguous: false } => ClassFind::Missing,
    }
}

fn kept<T>(raw: &Value, parse: impl Fn(&Value, usize) -> Result<T, RowProblem>) -> Vec<T> {
    raw.as_array()
        .unwrap()
        .iter()
        .enumerate()
        .filter_map(|(n, r)| parse(r, n).ok())
        .collect()
}

fn pair_map(i: &Value, key: &str) -> HashMap<String, String> {
    i[key]
        .as_object()
        .unwrap()
        .iter()
        .map(|(k, v)| (k.clone(), v.as_str().unwrap().to_owned()))
        .collect()
}

#[test]
fn fees_are_planned_like_the_legacy() {
    parity_kit::run("bulk_plan_fees", EXACT, |i| {
        let rows = kept(&i["raw"], |r, n| {
            fee_row(r, n, &text(i, "currency"), year(i))
        });
        let classes = classes_of(i);
        let have: Vec<(String, Option<String>)> = i["have"]
            .as_array()
            .unwrap()
            .iter()
            .map(|h| (text(h, "name"), h["classId"].as_str().map(str::to_owned)))
            .collect();
        serde_json::to_value(plan_fees(&rows, &finder(&classes), &have)).unwrap()
    })
    .unwrap();
}

#[test]
fn dues_are_planned_like_the_legacy() {
    parity_kit::run("bulk_plan_dues", EXACT, |i| {
        let rows = kept(&i["raw"], |r, n| {
            due_row(r, n, &text(i, "currency"), year(i))
        });
        let existing: Vec<(String, String, i64, String)> = i["existing"]
            .as_array()
            .unwrap()
            .iter()
            .map(|e| {
                (
                    text(e, "studentId"),
                    text(e, "name"),
                    e["amount"].as_i64().unwrap(),
                    text(e, "dueDate"),
                )
            })
            .collect();
        serde_json::to_value(plan_dues(
            &rows,
            &pair_map(i, "students"),
            &existing,
            &text(i, "today"),
        ))
        .unwrap()
    })
    .unwrap();
}

#[test]
fn guardians_are_planned_like_the_legacy() {
    parity_kit::run("bulk_plan_guardians", EXACT, |i| {
        let rows = kept(&i["raw"], guardian_row);
        let have: Vec<HeldAdult> = i["have"]
            .as_array()
            .unwrap()
            .iter()
            .map(|h| HeldAdult {
                student_id: text(h, "studentId"),
                name: text(h, "name"),
                phone: text(h, "phone"),
            })
            .collect();
        serde_json::to_value(plan_guardians(&rows, &pair_map(i, "students"), &have)).unwrap()
    })
    .unwrap();
}

#[test]
fn applicants_are_planned_like_the_legacy() {
    parity_kit::run("bulk_plan_applicants", EXACT, |i| {
        let rows = kept(&i["raw"], |r, n| applicant_row(r, n, year(i)));
        let classes = classes_of(i);
        let have: Vec<StoredApplicant> = i["have"]
            .as_array()
            .unwrap()
            .iter()
            .map(|h| StoredApplicant {
                first_name: text(h, "firstName"),
                last_name: text(h, "lastName"),
                phone: text(h, "phone"),
                email: text(h, "email"),
                date_of_birth: h["dateOfBirth"].as_str().map(str::to_owned),
            })
            .collect();
        let mut out =
            serde_json::to_value(plan_applicants(&rows, &finder(&classes), &have)).unwrap();
        for added in out["toAdd"].as_array_mut().unwrap() {
            added.as_object_mut().unwrap().remove("className");
        }
        out
    })
    .unwrap();
}

#[test]
fn invitations_are_planned_like_the_legacy() {
    let roles = assignable();
    parity_kit::run("bulk_plan_invites", EXACT, |i| {
        let rows = kept(&i["raw"], |r, n| invite_row(r, n, &roles, DEFAULT_ROLE));
        let members: HashSet<String> = i["members"]
            .as_array()
            .unwrap()
            .iter()
            .map(|m| m.as_str().unwrap().to_owned())
            .collect();
        serde_json::to_value(plan_invites(&rows, &members)).unwrap()
    })
    .unwrap();
}

#[test]
fn classes_are_planned_like_the_legacy() {
    parity_kit::run("bulk_plan_classes", EXACT, |i| {
        let rows = kept(&i["raw"], class_row);
        let have: Vec<StoredClass> = i["have"]
            .as_array()
            .unwrap()
            .iter()
            .map(|c| StoredClass {
                id: text(c, "id"),
                name: text(c, "name"),
                position: 0,
                sections: c["sections"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|s| text(s, "name"))
                    .collect(),
            })
            .collect();
        serde_json::to_value(plan_classes(&merge_classes(rows), &have)).unwrap()
    })
    .unwrap();
}

#[test]
fn repeats_are_refused_like_the_legacy() {
    parity_kit::run("bulk_refuse_repeats", EXACT, |i| {
        let rows: Vec<(i64, String)> = i["values"]
            .as_array()
            .unwrap()
            .iter()
            .enumerate()
            .map(|(n, v)| {
                (
                    i64::try_from(n).unwrap() + 1,
                    v.as_str().unwrap().to_owned(),
                )
            })
            .collect();
        let used: HashSet<String> = i["used"]
            .as_array()
            .unwrap()
            .iter()
            .map(|u| u.as_str().unwrap().to_owned())
            .collect();
        let (kept, problems) = refuse_repeats(
            rows,
            |r| r.0,
            |r| Some(r.1.clone()),
            &used,
            |v| format!("{v} is listed twice."),
        );
        json!({"kept": kept.iter().map(|r| r.0).collect::<Vec<_>>(), "problems": problems})
    })
    .unwrap();
}
