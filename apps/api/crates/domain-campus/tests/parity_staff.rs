//! A/B parity: the staff register's rules against `legacy/src/staff/staff-fields.ts`,
//! `staff-import-rows.ts` and `records/changes/{staff,student}-changes.ts`, which
//! `parity/gen/staff.ts` ran on 200 seeds.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::too_many_lines
)]

use domain_campus::staff::{
    RowRead, StaffView, describe_changes, parse_category, parse_gender, parse_staff_row,
    parse_status, staff_changes,
};
use serde_json::{Value, json};

const EXACT: f64 = 0.0;

#[test]
fn the_words_for_a_type_of_work_a_status_and_a_gender_match() {
    parity_kit::run("staff_words", EXACT, |i| {
        let word = i["word"].as_str().unwrap();
        let (category, status, gender) =
            (parse_category(word), parse_status(word), parse_gender(word));
        json!({
            "category": category.ok().flatten(),
            "status": status.ok().flatten(),
            "gender": gender.ok().flatten(),
            "categoryKnown": category.is_ok(),
            "statusKnown": status.is_ok(),
            "genderKnown": gender.is_ok(),
        })
    })
    .unwrap();
}

#[test]
fn a_spreadsheet_row_is_read_or_refused_like_the_legacy() {
    parity_kit::run("staff_import_row", EXACT, |i| {
        let year = i["year"].as_i64().unwrap();
        let index = usize::try_from(i["index"].as_i64().unwrap()).unwrap();
        match parse_staff_row(&i["raw"], index, year) {
            RowRead::Staff(row) => json!({"ok": row}),
            RowRead::Problem { line, message } => {
                json!({"err": {"line": line, "message": message}})
            }
        }
    })
    .unwrap();
}

fn view(v: &Value) -> StaffView {
    let text = |k: &str| v[k].as_str().unwrap_or_default().to_owned();
    let opt = |k: &str| v[k].as_str().map(str::to_owned);
    StaffView {
        first_name: text("firstName"),
        last_name: text("lastName"),
        employee_id: opt("employeeId"),
        category: text("category"),
        designation: text("designation"),
        department: text("department"),
        status: text("status"),
        gender: opt("gender"),
        date_of_birth: opt("dateOfBirth"),
        joined_on: opt("joinedOn"),
        phone: text("phone"),
        email: text("email"),
        address: text("address"),
        qualification: text("qualification"),
    }
}

#[test]
fn what_changed_and_how_the_timeline_words_it_match() {
    parity_kit::run("staff_changes", EXACT, |i| {
        let changes = staff_changes(&view(&i["before"]), &view(&i["after"]));
        let said = (!changes.is_empty()).then(|| describe_changes(&changes));
        json!({"changes": changes, "said": said})
    })
    .unwrap();
}
