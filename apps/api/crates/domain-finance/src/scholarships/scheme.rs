//! A scheme as it is written, and what is wrong with it.

use std::collections::HashSet;

use domain_core::text::{collapse_spaces, is_js_space};
use serde::{Deserialize, Serialize};

use super::plan::Kind;

/// The most text each part of a scheme may hold, in UTF-16 units as the legacy counted them.
pub mod limits {
    /// The scheme's name.
    pub const NAME: usize = 80;
    /// The funder.
    pub const FUNDER: usize = 120;
    /// The description, and who may have it.
    pub const TEXT: usize = 1000;
    /// A decision note or the reason an award is taken back.
    pub const NOTE: usize = 300;
    /// An application's statement.
    pub const STATEMENT: usize = 1000;
    /// The kinds of charge a scheme may name.
    pub const CHARGE_NAMES: usize = 10;
    /// One charge name.
    pub const CHARGE_NAME: usize = 80;
    /// Ten thousand hundredths of a percent is the whole charge.
    pub const MAX_BASIS_POINTS: i64 = 10_000;
}

/// A scheme as it is written.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SchemeInput {
    /// What it is called.
    pub name: String,
    /// What it is for.
    pub description: String,
    /// Who pays for it.
    pub funder: String,
    /// Who may have it.
    pub eligibility: String,
    /// Share or fixed sum.
    pub kind: Kind,
    /// Hundredths of a percent for a share, minor units for a fixed sum.
    pub value: i64,
    /// The kinds of charge it touches, as [`normalize_charge_names`] keeps them.
    pub charge_names: Vec<String>,
    /// First day it covers.
    pub valid_from: String,
    /// Last day it covers.
    pub valid_to: String,
    /// What it may give in all, or `None` for no limit.
    pub budget: Option<i64>,
    /// How many awards it may have in force, or `None` for no limit.
    pub seats: Option<i64>,
}

/// Charge names as they are kept: trimmed, spaces collapsed, lower case, once each.
///
/// ```
/// use domain_finance::scholarships::normalize_charge_names;
///
/// let names = ["  Tuition  Fee", "tuition fee", "", "BUS"].map(String::from);
/// assert_eq!(normalize_charge_names(&names), ["tuition fee", "bus"]);
/// ```
#[must_use]
pub fn normalize_charge_names(names: &[String]) -> Vec<String> {
    let mut seen = HashSet::new();
    let mut kept = Vec::new();
    for name in names {
        let clean = collapse_spaces(name).to_lowercase();
        if !clean.is_empty() && seen.insert(clean.clone()) {
            kept.push(clean);
        }
    }
    kept
}

fn units(text: &str) -> usize {
    text.encode_utf16().count()
}

/// `^\d{4}-\d{2}-\d{2}$`: the shape of a day, not whether it exists.
fn day_shaped(text: &str) -> bool {
    let b = text.as_bytes();
    b.len() == 10
        && b.iter().enumerate().all(|(i, c)| {
            if matches!(i, 4 | 7) {
                *c == b'-'
            } else {
                c.is_ascii_digit()
            }
        })
}

/// What is wrong with a scheme, in words; empty when it may be saved.
///
/// ```
/// use domain_finance::scholarships::{scheme_problems, Kind, SchemeInput};
///
/// let mut scheme = SchemeInput {
///     name: "Merit".into(), description: String::new(), funder: String::new(),
///     eligibility: String::new(), kind: Kind::Percent, value: 5_000,
///     charge_names: vec![], valid_from: "2026-01-01".into(), valid_to: "2026-12-31".into(),
///     budget: None, seats: None,
/// };
/// assert!(scheme_problems(&scheme).is_empty());
/// scheme.value = 10_001;
/// assert_eq!(scheme_problems(&scheme), ["A scholarship cannot take off more than the whole charge."]);
/// ```
#[must_use]
pub fn scheme_problems(input: &SchemeInput) -> Vec<String> {
    let mut problems = Vec::new();
    let name = input.name.trim_matches(is_js_space);
    if name.is_empty() {
        problems.push("Give the scheme a name.".to_owned());
    }
    if units(name) > limits::NAME {
        problems.push(format!("Keep the name under {} characters.", limits::NAME));
    }
    if units(&input.funder) > limits::FUNDER {
        problems.push(format!(
            "Keep the funder under {} characters.",
            limits::FUNDER
        ));
    }
    if units(&input.description) > limits::TEXT {
        problems.push(format!(
            "Keep the description under {} characters.",
            limits::TEXT
        ));
    }
    if units(&input.eligibility) > limits::TEXT {
        problems.push(format!(
            "Keep who may have it under {} characters.",
            limits::TEXT
        ));
    }
    if input.value <= 0 {
        problems.push(
            match input.kind {
                Kind::Percent => "Enter the share it takes off.",
                Kind::Fixed => "Enter the amount it gives.",
            }
            .to_owned(),
        );
    } else if input.kind == Kind::Percent && input.value > limits::MAX_BASIS_POINTS {
        problems.push("A scholarship cannot take off more than the whole charge.".to_owned());
    }
    let names = normalize_charge_names(&input.charge_names);
    if names.len() > limits::CHARGE_NAMES {
        problems.push(format!(
            "Name at most {} kinds of charge.",
            limits::CHARGE_NAMES
        ));
    }
    if names.iter().any(|one| units(one) > limits::CHARGE_NAME) {
        problems.push(format!(
            "Keep a charge name under {} characters.",
            limits::CHARGE_NAME
        ));
    }
    if !day_shaped(&input.valid_from) || !day_shaped(&input.valid_to) {
        problems.push("Choose the days it covers.".to_owned());
    } else if input.valid_from > input.valid_to {
        problems.push("It cannot end before it starts.".to_owned());
    }
    if input.budget.is_some_and(|budget| budget <= 0) {
        problems
            .push("The budget must be more than nothing, or left empty for no limit.".to_owned());
    }
    if input.seats.is_some_and(|seats| seats <= 0) {
        problems.push(
            "The number of awards must be more than nothing, or left empty for no limit."
                .to_owned(),
        );
    }
    problems
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scheme() -> SchemeInput {
        SchemeInput {
            name: "Merit".into(),
            description: String::new(),
            funder: String::new(),
            eligibility: String::new(),
            kind: Kind::Fixed,
            value: 100,
            charge_names: vec![],
            valid_from: "2026-01-01".into(),
            valid_to: "2026-12-31".into(),
            budget: Some(1),
            seats: Some(1),
        }
    }

    #[test]
    fn a_good_scheme_has_no_problems_and_every_bad_part_is_named() {
        assert_eq!(scheme_problems(&scheme()), Vec::<String>::new());
        let mut bad = scheme();
        bad.name = "  ".into();
        bad.value = 0;
        bad.valid_to = "2025-01-01".into();
        bad.budget = Some(0);
        bad.seats = Some(-1);
        assert_eq!(
            scheme_problems(&bad),
            [
                "Give the scheme a name.",
                "Enter the amount it gives.",
                "It cannot end before it starts.",
                "The budget must be more than nothing, or left empty for no limit.",
                "The number of awards must be more than nothing, or left empty for no limit.",
            ]
        );
    }

    #[test]
    fn lengths_count_utf16_units() {
        let mut long = scheme();
        long.name = "😀".repeat(41);
        assert_eq!(
            scheme_problems(&long),
            ["Keep the name under 80 characters."]
        );
        long.name = "😀".repeat(40);
        assert_eq!(scheme_problems(&long), Vec::<String>::new());
    }
}
