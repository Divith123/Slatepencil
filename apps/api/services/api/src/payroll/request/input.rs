//! The payroll request bodies and query strings, judged as `payroll.dto.ts` declared them.
//! `tests/parity/finance/payroll_dto.rs` holds each one to the legacy pipe on seeded input.

use api_contract::ApiError;
use serde_json::{Map, Value};

use crate::payroll::{
    request::classes::{
        BALANCES, CLAIM, CLAIM_DECISION, DATE_QUERY, LEAVE_DECISION, LEAVE_REQUEST, LEAVE_TYPE,
        LINE, LIST_QUERY, MY_LEAVE, RUN, SHIFTS, STRUCTURE, TIME,
    },
    request::validate::{Prop, object},
};

/// What a request body or query said, after the class judged it: only the declared fields, text
/// trimmed and numbers read.
#[derive(Debug, Clone, Default)]
pub struct Body(Map<String, Value>);

impl Body {
    /// The text of a field, or `""` when it was not sent.
    #[must_use]
    pub fn text(&self, name: &str) -> &str {
        self.0.get(name).and_then(Value::as_str).unwrap_or_default()
    }

    /// The text of a field when it was sent as text.
    #[must_use]
    pub fn opt_text(&self, name: &str) -> Option<&str> {
        self.0.get(name).and_then(Value::as_str)
    }

    /// The whole number of a field.
    #[must_use]
    pub fn whole(&self, name: &str) -> Option<i64> {
        self.0.get(name).and_then(Value::as_i64)
    }

    /// A yes or no.
    #[must_use]
    pub fn flag(&self, name: &str) -> bool {
        self.0
            .get(name)
            .and_then(Value::as_bool)
            .unwrap_or_default()
    }

    /// The entries of a nested list. A list inside the list is refused, as is anything else that
    /// is not an object.
    ///
    /// # Errors
    ///
    /// The legacy sentence for an entry that is not an object.
    pub fn entries(&self, name: &str) -> Result<Vec<Self>, ApiError> {
        let Some(Value::Array(items)) = self.0.get(name) else {
            return Ok(Vec::new());
        };
        items
            .iter()
            .map(|item| match item {
                Value::Object(map) => Ok(Self(map.clone())),
                _ => Err(ApiError::invalid(format!(
                    "each value in nested property {name} must be either object or array"
                ))),
            })
            .collect()
    }

    /// The kept fields as an object.
    #[must_use]
    pub fn into_value(self) -> Value {
        Value::Object(self.0)
    }
}

fn judged(body: &Value, class: &[(&'static str, Prop)]) -> Result<Body, ApiError> {
    object(body, class).map(Body)
}

macro_rules! reader {
    ($(#[$doc:meta])* $name:ident, $class:ident) => {
        $(#[$doc])*
        ///
        /// # Errors
        ///
        /// The sentence of the first field that is wrong.
        pub fn $name(body: &Value) -> Result<Body, ApiError> {
            judged(body, &$class)
        }
    };
}

reader!(
    /// A new version of what one person is paid (`SalaryStructureBody`).
    structure_body,
    STRUCTURE
);
reader!(
    /// A kind of leave (`LeaveTypeBody`).
    leave_type_body,
    LEAVE_TYPE
);
reader!(
    /// An ask for time away made on someone's behalf (`LeaveRequestBody`).
    leave_request_body,
    LEAVE_REQUEST
);
reader!(
    /// The decision on a leave ask (`LeaveDecisionBody`).
    leave_decision_body,
    LEAVE_DECISION
);
reader!(
    /// What one person is granted for one year (`LeaveBalancesBody`).
    balances_body,
    BALANCES
);
reader!(
    /// A day of staff time (`StaffTimeBody`).
    time_body,
    TIME
);
reader!(
    /// The week one person keeps (`StaffShiftsBody`).
    shifts_body,
    SHIFTS
);
reader!(
    /// A month to prepare pay for (`PayRunBody`).
    run_body,
    RUN
);
reader!(
    /// A line added to one payslip by hand (`PayslipLineBody`).
    line_body,
    LINE
);
reader!(
    /// A reimbursement claim (`ClaimBody`).
    claim_body,
    CLAIM
);
reader!(
    /// The decision on a claim (`ClaimDecisionBody`).
    claim_decision_body,
    CLAIM_DECISION
);
reader!(
    /// A member of staff's own ask for time away (`MyLeaveBody`).
    my_leave_body,
    MY_LEAVE
);
reader!(
    /// The leave and claim lists' query string (`PayrollListQueryDto`).
    list_query,
    LIST_QUERY
);
reader!(
    /// The time and balances reads' query string (`PayrollDateQueryDto`).
    date_query,
    DATE_QUERY
);
