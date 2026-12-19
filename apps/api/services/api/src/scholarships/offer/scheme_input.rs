//! The scheme a request body describes, or the sentences that say what is wrong with it.

use api_contract::ApiError;
use domain_core::{calendar::is_day, money::MAX_SAFE_MINOR};
use domain_finance::scholarships::{Kind, SchemeInput, normalize_charge_names, scheme_problems};

use crate::scholarships::model::SchemeRow;

/// A number the DTO read as whole, kept inside what the web app and the database can hold.
fn clamped(kept: &crate::fees::Kept, name: &str) -> Option<i64> {
    kept.get(name).and_then(serde_json::Value::as_f64).map(|n| {
        #[allow(clippy::cast_possible_truncation)]
        let whole = n.clamp(-1.0e18, 1.0e18) as i64;
        whole
    })
}

/// The scheme a body describes, or the sentences that say what is wrong with it.
pub(in crate::scholarships) fn scheme_input(
    kept: &crate::fees::Kept,
) -> Result<SchemeInput, ApiError> {
    let text = |name: &str| kept.text(name).unwrap_or_default().trim().to_owned();
    let names: Vec<String> = kept
        .get("chargeNames")
        .and_then(serde_json::Value::as_array)
        .map_or_default(|items| {
            items
                .iter()
                .filter_map(|v| v.as_str().map(str::to_owned))
                .collect()
        });
    let input = SchemeInput {
        name: text("name"),
        description: text("description"),
        funder: text("funder"),
        eligibility: text("eligibility"),
        kind: if kept.text("kind") == Some("fixed") {
            Kind::Fixed
        } else {
            Kind::Percent
        },
        value: clamped(kept, "value").unwrap_or(0),
        charge_names: normalize_charge_names(&names),
        valid_from: kept.text("validFrom").unwrap_or_default().to_owned(),
        valid_to: kept.text("validTo").unwrap_or_default().to_owned(),
        budget: clamped(kept, "budget"),
        seats: clamped(kept, "seats"),
    };
    let mut problems = scheme_problems(&input);
    let days = "Choose the days it covers.";
    let real = |day: &str| is_day(day) && !day.starts_with("0000");
    let unreal = !real(&input.valid_from) || !real(&input.valid_to);
    if unreal && !problems.iter().any(|p| p == days) {
        problems.push(days.to_owned());
    }
    if input.value > MAX_SAFE_MINOR {
        problems.push(
            match input.kind {
                Kind::Percent => "A scholarship cannot take off more than the whole charge.",
                Kind::Fixed => "Enter the amount it gives.",
            }
            .to_owned(),
        );
    }
    if input.budget.is_some_and(|b| b > MAX_SAFE_MINOR) {
        problems.push(format!("Keep the budget under {MAX_SAFE_MINOR}."));
    }
    if input.seats.is_some_and(|s| s > i64::from(i32::MAX)) {
        problems.push(format!("Keep the number of awards under {}.", i32::MAX));
    }
    if problems.is_empty() {
        Ok(input)
    } else {
        Err(ApiError::invalid(problems.join(" ")))
    }
}

pub(in crate::scholarships) fn terms_changed(current: &SchemeRow, next: &SchemeInput) -> bool {
    let kind = if next.kind == Kind::Fixed {
        "fixed"
    } else {
        "percent"
    };
    current.kind != kind
        || current.value != next.value
        || current.valid_from != next.valid_from
        || current.valid_to != next.valid_to
        || current.charge_names != next.charge_names
}
