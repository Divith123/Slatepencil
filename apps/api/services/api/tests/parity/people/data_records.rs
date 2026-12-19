//! A/B parity: each list's headings in an institution's own words, the field of its import that
//! each column fills and the permission it asks for, against the legacy datasets, run on seeded
//! institutions (`parity/gen/data-records.ts`).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)]

use api::data_records::{Context, Dataset};
use domain_institution::vocabulary::terms_of_workspace;
use serde_json::{Value, json};

#[test]
fn headings_import_fields_and_permission_are_the_legacy_ones() {
    parity_kit::run("data_records_dataset", 0.0, |i| {
        let text = |name: &str| i[name].as_str().unwrap_or_default().to_owned();
        let context = Context {
            workspace_id: "w".to_owned(),
            currency: text("currency"),
            terms: terms_of_workspace(
                &text("type"),
                &text("institutionKind"),
                &text("countryCode"),
                &i["registration"],
            ),
        };
        let dataset = Dataset::from_id(i["dataset"].as_str().unwrap()).unwrap();
        json!({
            "columns": dataset.columns(&context),
            "importKeys": dataset.import_keys().iter().map(|k| k.map_or(Value::Null, |k| json!(k))).collect::<Vec<_>>(),
            "permission": dataset.permission(),
        })
    })
    .unwrap();
}
