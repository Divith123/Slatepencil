//! How a draft payslip adds up: the basic pay, the salary version's lines, the unpaid leave the
//! month holds back and the approved claims it settles.

/// Whether a payslip line pays more in or holds part of the pay back.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LineKind {
    /// Adds to the pay.
    Earning,
    /// Holds part of it back.
    Deduction,
}

impl LineKind {
    /// How the database and the screens write it.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Earning => "earning",
            Self::Deduction => "deduction",
        }
    }
}

/// Whether a recurring part of a salary adds to the pay or holds part of it back.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ComponentKind {
    /// Becomes an earning.
    Allowance,
    /// Becomes a deduction.
    Deduction,
}

/// One recurring part of a salary version.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Component {
    /// Allowance or deduction.
    pub kind: ComponentKind,
    /// Its name on the slip.
    pub label: String,
    /// Minor units.
    pub amount: i64,
}

/// An approved claim waiting to be settled.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Claim {
    /// The claim.
    pub id: String,
    /// What it was for.
    pub label: String,
    /// Minor units.
    pub amount: i64,
}

/// One row of a draft payslip.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DraftLine {
    /// Earning or deduction.
    pub kind: LineKind,
    /// Its name on the slip.
    pub label: String,
    /// Minor units.
    pub amount: i64,
    /// The claim a reimbursement row settles.
    pub claim_id: Option<String>,
}

/// What a payslip adds up to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Totals {
    /// Everything that pays in.
    pub gross: i64,
    /// Everything held back.
    pub deductions: i64,
    /// Gross minus deductions.
    pub net: i64,
}

/// A payslip before it is written.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Draft {
    /// Its rows.
    pub lines: Vec<DraftLine>,
    /// What they add up to.
    pub totals: Totals,
}

/// `Unpaid leave (1 day)`, `Unpaid leave (3 days)`.
///
/// ```
/// use domain_finance::payroll::unpaid_label;
///
/// assert_eq!(unpaid_label(1), "Unpaid leave (1 day)");
/// assert_eq!(unpaid_label(3), "Unpaid leave (3 days)");
/// ```
#[must_use]
pub fn unpaid_label(days: i64) -> String {
    format!(
        "Unpaid leave ({days} {})",
        if days == 1 { "day" } else { "days" }
    )
}

/// Adds up rows: earnings are the gross, deductions are held back.
///
/// ```
/// use domain_finance::payroll::{LineKind, totals};
///
/// let sum = totals([(LineKind::Earning, 500), (LineKind::Deduction, 120)]);
/// assert_eq!((sum.gross, sum.deductions, sum.net), (500, 120, 380));
/// ```
pub fn totals(rows: impl IntoIterator<Item = (LineKind, i64)>) -> Totals {
    let (mut gross, mut deductions) = (0, 0);
    for (kind, amount) in rows {
        match kind {
            LineKind::Earning => gross += amount,
            LineKind::Deduction => deductions += amount,
        }
    }
    Totals {
        gross,
        deductions,
        net: gross - deductions,
    }
}

/// The payslip of one person for one month: the basic pay, the salary version's lines, the unpaid
/// leave held back at `per_diem` a day, and the claims it settles.
///
/// ```
/// use domain_finance::payroll::{Claim, Component, ComponentKind, draft_payslip};
///
/// let slip = draft_payslip(
///     2_200_000,
///     &[
///         Component { kind: ComponentKind::Allowance, label: "House rent".into(), amount: 200_000 },
///         Component { kind: ComponentKind::Deduction, label: "Pension".into(), amount: 100_000 },
///     ],
///     2,
///     100_000,
///     &[Claim { id: "c1".into(), label: "Taxi".into(), amount: 50_000 }],
/// );
/// assert_eq!(slip.totals.gross, 2_450_000);
/// assert_eq!(slip.totals.deductions, 300_000);
/// assert_eq!(slip.totals.net, 2_150_000);
/// assert_eq!(slip.lines.len(), 5);
/// ```
#[must_use]
pub fn draft_payslip(
    basic: i64,
    components: &[Component],
    unpaid_days: i64,
    per_diem: i64,
    claims: &[Claim],
) -> Draft {
    let line = |kind, label: &str, amount, claim_id| DraftLine {
        kind,
        label: label.to_owned(),
        amount,
        claim_id,
    };
    let mut lines = vec![line(LineKind::Earning, "Basic pay", basic, None)];
    for component in components {
        let kind = match component.kind {
            ComponentKind::Allowance => LineKind::Earning,
            ComponentKind::Deduction => LineKind::Deduction,
        };
        lines.push(line(kind, &component.label, component.amount, None));
    }
    if unpaid_days > 0 {
        lines.push(line(
            LineKind::Deduction,
            &unpaid_label(unpaid_days),
            per_diem * unpaid_days,
            None,
        ));
    }
    for claim in claims {
        lines.push(line(
            LineKind::Earning,
            &format!("Reimbursement: {}", claim.label),
            claim.amount,
            Some(claim.id.clone()),
        ));
    }
    let totals = totals(lines.iter().map(|l| (l.kind, l.amount)));
    Draft { lines, totals }
}
