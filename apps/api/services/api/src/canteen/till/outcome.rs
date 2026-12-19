//! How an attempt to take an order ended, and what the till is told.

use serde::Serialize;
use serde_json::json;
use utoipa::ToSchema;

use crate::canteen::model::{CanteenOrder, Student};

/// What came of an order. A refusal is an answer, not a failure of the request.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct CanteenOrderResult {
    /// `paid`, `blocked` (a dish was not fit for the student) or `declined`.
    pub outcome: &'static str,
    /// What to tell the person at the till.
    pub message: String,
    /// The order, once it is paid.
    pub order: Option<CanteenOrder>,
    /// What the wallet holds after a paid order (minor units).
    pub balance: Option<i64>,
    /// For a refusal on diet: the dishes and why.
    pub blocks: Vec<DietRefusal>,
    /// For a decline: `short`, `limit`, `stock` or `off_menu`.
    pub reason: Option<&'static str>,
    /// For `short`, what the wallet lacks; for `limit`, what the day's limit leaves (minor units).
    pub amount: Option<i64>,
}

/// A dish refused for a student, and why.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct DietRefusal {
    /// The dish.
    pub item_id: String,
    /// Its name.
    pub name: String,
    /// Why, in words.
    pub reasons: Vec<String>,
}

/// A sale refused for a diet is logged, after the rollback so the rollback cannot take the log too.
#[derive(Debug)]
pub(in crate::canteen) struct Logged {
    pub(in crate::canteen) day: String,
    pub(in crate::canteen) summary: String,
    pub(in crate::canteen) student_id: String,
}

/// A refusal: the answer, and what to log.
#[derive(Debug)]
pub(in crate::canteen) struct Refusal {
    pub(in crate::canteen) result: CanteenOrderResult,
    pub(in crate::canteen) logged: Option<Logged>,
}

/// How an attempt to take an order ended.
#[derive(Debug)]
pub(in crate::canteen) enum Taken {
    /// Written; commit.
    Paid(CanteenOrderResult),
    /// The same request had been taken before; nothing was written.
    Replay(CanteenOrderResult),
    /// Refused; roll back.
    Refused(Box<Refusal>),
    /// Another request with the same id won the race to write; roll back and look again.
    Raced,
}

/// What was asked for.
#[derive(Debug)]
pub(in crate::canteen) struct Placement {
    pub(in crate::canteen) student_id: String,
    /// Each dish once, with its quantity, in the order sent.
    pub(in crate::canteen) lines: Vec<(String, i64)>,
    pub(in crate::canteen) key: Option<String>,
}

impl Placement {
    /// What the request is a fingerprint of: the student and the dishes, whatever order they came in.
    pub(in crate::canteen) fn content(&self) -> serde_json::Value {
        let mut lines = self.lines.clone();
        lines.sort();
        json!({
            "studentId": self.student_id,
            "lines": lines.iter().map(|(item, qty)| json!({"itemId": item, "qty": qty})).collect::<Vec<_>>(),
        })
    }
}

pub(in crate::canteen) fn declined(
    reason: &'static str,
    message: impl Into<String>,
    amount: Option<i64>,
) -> Taken {
    Taken::Refused(Box::new(Refusal {
        result: CanteenOrderResult {
            outcome: "declined",
            message: message.into(),
            order: None,
            balance: None,
            blocks: Vec::new(),
            reason: Some(reason),
            amount,
        },
        logged: None,
    }))
}

pub(in crate::canteen) fn blocked(
    student: &Student,
    day: &str,
    blocks: &[(&str, &str, Vec<String>)],
) -> Taken {
    let sentences: Vec<String> = blocks.iter().map(|(_, _, s)| s.join(" ")).collect();
    Taken::Refused(Box::new(Refusal {
        result: CanteenOrderResult {
            outcome: "blocked",
            message: format!("Not sold: {}", sentences.join(" ")),
            order: None,
            balance: None,
            blocks: blocks
                .iter()
                .map(|(item_id, name, reasons)| DietRefusal {
                    item_id: (*item_id).to_owned(),
                    name: (*name).to_owned(),
                    reasons: reasons.clone(),
                })
                .collect(),
            reason: None,
            amount: None,
        },
        logged: Some(Logged {
            day: day.to_owned(),
            summary: format!(
                "A sale to {} was refused: {}",
                student.name,
                sentences.join(" ")
            ),
            student_id: student.id.clone(),
        }),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn placement(lines: &[(&str, i64)]) -> Placement {
        Placement {
            student_id: "s".into(),
            lines: lines.iter().map(|(i, q)| ((*i).to_owned(), *q)).collect(),
            key: Some("k".into()),
        }
    }

    #[test]
    fn what_a_request_id_stood_for_does_not_depend_on_the_order_of_the_lines() {
        use domain_core::idempotency::payload_hash;
        let a = placement(&[("x", 1), ("y", 2)]);
        let b = placement(&[("y", 2), ("x", 1)]);
        assert_eq!(payload_hash(&a.content()), payload_hash(&b.content()));
        let other = placement(&[("x", 1), ("y", 3)]);
        assert_ne!(payload_hash(&a.content()), payload_hash(&other.content()));
    }
}
