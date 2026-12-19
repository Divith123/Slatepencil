//! A/B parity: the `where` and `order by` the lists write against what Drizzle rendered from the
//! real legacy conditions (`parity/gen/admissions-filter.ts`, 1000 seeds): the same text, once
//! the `::date` the Rust binds need and the runs of space are set aside, and the same values bound
//! in the same order.

use domain_institution::admissions::read_sort;
use serde_json::{Value, json};

use crate::admissions::lists::filter::{
    Filter, Want, applicant_filter, applicant_order, lead_filter, match_filter,
};

fn flat(sql: &str) -> String {
    sql.replace("::date", "")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

fn shown(filter: &Filter) -> Value {
    json!({"sql": flat(&filter.sql), "params": filter.binds})
}

fn text<'a>(input: &'a Value, name: &str) -> Option<&'a str> {
    input.get(name).and_then(Value::as_str)
}

#[test]
fn the_lists_ask_the_database_what_the_legacy_asked_it() {
    parity_kit::run("admissions_filter", 0.0, |i| {
        let workspace = text(i, "workspace").unwrap();
        if i["kind"] == "matches" {
            return match match_filter(workspace, text(i, "phone"), text(i, "email")) {
                None => json!({"none": true}),
                Some(filter) => json!({"where": shown(&filter)}),
            };
        }
        let leads = i["kind"] == "leads";
        let want = Want {
            q: text(i, "q"),
            stage: text(i, "stage"),
            class_id: text(i, "classId"),
            source: text(i, "source"),
            owner: text(i, "owner"),
            overdue: text(i, "overdue") == Some("true"),
        };
        let filter = if leads {
            lead_filter(
                workspace,
                &want,
                text(i, "viewer").unwrap(),
                text(i, "today").unwrap(),
            )
        } else {
            applicant_filter(workspace, &want)
        };
        let sort = if leads {
            Some(text(i, "sort").unwrap_or("-enquired"))
        } else {
            text(i, "sort")
        };
        json!({"where": shown(&filter), "order": flat(&applicant_order(read_sort(sort)))})
    })
    .unwrap();
}
