//! The bodies and query strings of the workflows routes, judged as `workflows.dto.ts` declared
//! them. `tests/parity/platform/platform_dto.rs` holds each one to the legacy pipe on seeded input.

use api_contract::ApiError;
use serde_json::{Map, Value};

use crate::{
    http::{Check, Declared, LIMIT, OFFSET, Test},
    integrations::fields::{self, Each, Fields},
};

/// `@IsOptional() [@Trim()] @IsString() @MaxLength(max)`.
macro_rules! string {
    ($max:literal, $trim:literal) => {
        Declared {
            optional: true,
            trim: $trim,
            number: false,
            checks: &[
                Check::new(Test::IsString),
                Check::new(Test::MaxLength($max)),
            ],
        }
    };
}

const NAME: Declared<'static> = string!(160, true);
const DESCRIPTION: Declared<'static> = string!(1000, true);
const ROLE: Declared<'static> = string!(40, false);
const MEMBER: Declared<'static> = string!(80, false);
const NOTE: Declared<'static> = string!(1000, true);
const DETAILS: Declared<'static> = string!(4000, true);
const HOURS: Declared<'static> = Declared {
    optional: true,
    trim: false,
    number: true,
    checks: &[
        Check::said(Test::Int, "Enter the hours as a whole number."),
        Check::new(Test::Min(1)),
        Check::new(Test::Max(720)),
    ],
};
const AMOUNT: Declared<'static> = Declared {
    optional: true,
    trim: false,
    number: true,
    checks: &[
        Check::said(Test::Int, "Enter the amount as a whole number."),
        Check::new(Test::Min(0)),
    ],
};

fn steps(name: &str, raw: Option<&Value>) -> Result<Option<Value>, ApiError> {
    fields::array(
        name,
        raw,
        6,
        Each::Object("A step was not written as a step."),
    )
}

const FLOW: Fields<'static> = &[
    ("name", |n, r| fields::declared(n, r, &NAME)),
    ("description", |n, r| fields::declared(n, r, &DESCRIPTION)),
    ("askAmount", fields::boolean),
    ("escalateAfterHours", |n, r| fields::declared(n, r, &HOURS)),
    ("escalateRole", |n, r| fields::declared(n, r, &ROLE)),
    ("escalateMemberId", |n, r| fields::declared(n, r, &MEMBER)),
    ("steps", steps),
];
const SIMULATE: Fields<'static> = &[
    ("amount", |n, r| fields::declared(n, r, &AMOUNT)),
    ("requesterId", |n, r| fields::declared(n, r, &MEMBER)),
    ("flow", fields::object),
];

const FLOW_ID: Declared<'static> = Declared {
    optional: false,
    trim: false,
    number: false,
    checks: &[Check::said(
        Test::Uuid,
        "Choose what you are asking approval for.",
    )],
};
const TITLE: Declared<'static> = Declared {
    optional: false,
    trim: true,
    number: false,
    checks: &[
        Check::said(Test::IsString, "Say what you are asking approval for."),
        Check::new(Test::MaxLength(240)),
    ],
};
const START: Fields<'static> = &[
    ("flowId", |n, r| fields::declared(n, r, &FLOW_ID)),
    ("title", |n, r| fields::declared(n, r, &TITLE)),
    ("details", |n, r| fields::declared(n, r, &DETAILS)),
    ("amount", |n, r| fields::declared(n, r, &AMOUNT)),
];

const DECISION_WORD: Declared<'static> = Declared {
    optional: false,
    trim: false,
    number: false,
    checks: &[Check::said(
        Test::IsIn(&["approve", "reject"]),
        "Approve or reject.",
    )],
};
const STEP: Declared<'static> = Declared {
    optional: true,
    trim: false,
    number: true,
    checks: &[Check::new(Test::Int), Check::new(Test::Min(1))],
};
const DECISION: Fields<'static> = &[
    ("decision", |n, r| fields::declared(n, r, &DECISION_WORD)),
    ("note", |n, r| fields::declared(n, r, &NOTE)),
    ("step", |n, r| fields::declared(n, r, &STEP)),
];
const NOTE_ONLY: Fields<'static> = &[("note", |n, r| fields::declared(n, r, &NOTE))];

const MEMBER_ID: Declared<'static> = Declared {
    optional: false,
    trim: false,
    number: false,
    checks: &[Check::new(Test::IsString), Check::new(Test::MaxLength(80))],
};
const REASSIGN: Fields<'static> = &[
    ("memberId", |n, r| fields::declared(n, r, &MEMBER_ID)),
    ("note", |n, r| fields::declared(n, r, &NOTE)),
];

const STATE: Declared<'static> = Declared {
    optional: true,
    trim: false,
    number: false,
    checks: &[Check::new(Test::IsIn(&[
        "pending",
        "approved",
        "rejected",
        "cancelled",
    ]))],
};
const STALLED: Declared<'static> = Declared {
    optional: true,
    trim: false,
    number: false,
    checks: &[Check::new(Test::IsIn(&["1"]))],
};
const CASE_FLOW: Declared<'static> = Declared {
    optional: true,
    trim: false,
    number: false,
    checks: &[Check::new(Test::Uuid)],
};
const WORDS: Declared<'static> = Declared {
    optional: true,
    trim: true,
    number: false,
    checks: &[Check::new(Test::IsString), Check::new(Test::MaxLength(80))],
};
const CASES: Fields<'static> = &[
    ("state", |n, r| fields::blank_is_absent(n, r, &STATE)),
    ("stalled", |n, r| fields::blank_is_absent(n, r, &STALLED)),
    ("flowId", |n, r| fields::blank_is_absent(n, r, &CASE_FLOW)),
    ("q", |n, r| fields::blank_is_absent(n, r, &WORDS)),
    ("limit", |n, r| fields::declared(n, r, &LIMIT)),
    ("offset", |n, r| fields::declared(n, r, &OFFSET)),
];
const SCOPE: Declared<'static> = Declared {
    optional: true,
    trim: false,
    number: false,
    checks: &[Check::new(Test::IsIn(&["waiting", "mine"]))],
};
const QUEUE: Fields<'static> = &[("scope", |n, r| fields::blank_is_absent(n, r, &SCOPE))];

macro_rules! dto {
    ($(#[$doc:meta])* $name:ident, $fields:ident) => {
        $(#[$doc])*
        ///
        /// # Errors
        ///
        /// The sentence of the first field that is wrong.
        pub fn $name(body: &Value) -> Result<Map<String, Value>, ApiError> {
            fields::run(body, $fields)
        }
    };
}

dto!(
    /// A flow as it is written (`FlowBody`), with only the fields that were sent.
    flow_body,
    FLOW
);
dto!(
    /// A flow to try (`SimulateBody`).
    simulate_body,
    SIMULATE
);
dto!(
    /// A request to start (`StartBody`).
    start_body,
    START
);
dto!(
    /// A decision (`DecisionBody`).
    decision_body,
    DECISION
);
dto!(
    /// A note (`NoteBody`).
    note_body,
    NOTE_ONLY
);
dto!(
    /// A step handed to a person (`ReassignBody`).
    reassign_body,
    REASSIGN
);
dto!(
    /// The case list's query string (`CaseQueryDto`).
    cases_query,
    CASES
);
dto!(
    /// The queue's query string (`QueueQueryDto`).
    queue_query,
    QUEUE
);
