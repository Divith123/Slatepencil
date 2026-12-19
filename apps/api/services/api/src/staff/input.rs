//! The staff bodies and query strings, judged as `staff.dto.ts` declared them, and the fields of a
//! record read as people write them. `tests/parity/people/staff_dto.rs` holds the bodies to the legacy
//! pipe on seeded input.

use api_contract::ApiError;
use domain_campus::staff::{parse_category, parse_gender, parse_status};
use domain_core::{
    loose::{Reading, parse_date, parse_email, parse_phone},
    text::clean_text,
};
use serde_json::Value;

use crate::http::{
    Check, Checked, Declared, Field, PAGE_RULES, Params, Rule, SEARCH_RULE, Test, check,
    query_object, validator_length,
};

const fn text(trim: bool, optional: bool, checks: &'static [Check]) -> Declared<'static> {
    Declared {
        optional,
        trim,
        number: false,
        checks,
    }
}

const NAME_SAID: &str = "Enter the staff member's name.";

const FIRST_NAME: [Check; 3] = [
    Check::said(Test::IsString, NAME_SAID),
    Check::said(Test::NotEmpty, NAME_SAID),
    Check::said(Test::MaxLength(80), "Keep the name under 80 characters."),
];

macro_rules! short {
    ($max:expr) => {
        &[
            Check::new(Test::IsString),
            Check::new(Test::MaxLength($max)),
        ]
    };
}

const FIRST_REQUIRED: Declared<'static> = text(true, false, &FIRST_NAME);
const FIRST_OPTIONAL: Declared<'static> = text(true, true, &FIRST_NAME);
const TRIMMED_80: Declared<'static> = text(true, true, short!(80));
const TRIMMED_40: Declared<'static> = text(true, true, short!(40));
const TRIMMED_500: Declared<'static> = text(true, true, short!(500));
const TRIMMED_160: Declared<'static> = text(true, true, short!(160));
const PLAIN_20: Declared<'static> = text(false, true, short!(20));
const PLAIN_40: Declared<'static> = text(false, true, short!(40));
const PLAIN_160: Declared<'static> = text(false, true, short!(160));

const fn fields(first: &'static Declared<'static>) -> [(&'static str, Rule); 14] {
    [
        ("firstName", Rule::Declared(first)),
        ("lastName", Rule::Declared(&TRIMMED_80)),
        ("employeeId", Rule::Declared(&TRIMMED_40)),
        ("category", Rule::Declared(&PLAIN_20)),
        ("designation", Rule::Declared(&TRIMMED_80)),
        ("department", Rule::Declared(&TRIMMED_80)),
        ("gender", Rule::Declared(&PLAIN_20)),
        ("dateOfBirth", Rule::Declared(&PLAIN_40)),
        ("joinedOn", Rule::Declared(&PLAIN_40)),
        ("phone", Rule::Declared(&PLAIN_40)),
        ("email", Rule::Declared(&PLAIN_160)),
        ("address", Rule::Declared(&TRIMMED_500)),
        ("qualification", Rule::Declared(&TRIMMED_160)),
        ("status", Rule::Declared(&PLAIN_20)),
    ]
}

const CREATE: [(&str, Rule); 14] = fields(&FIRST_REQUIRED);
const CHANGE: [(&str, Rule); 14] = fields(&FIRST_OPTIONAL);

const ROLE_FIELD: Declared<'static> = Declared {
    optional: false,
    trim: false,
    number: false,
    checks: &[
        Check::said(Test::IsString, "Choose a role."),
        Check::new(Test::MaxLength(40)),
    ],
};

/// A staff body as the class judged it, with the invitation it asked for.
#[derive(Debug)]
pub struct StaffBody {
    checked: Checked,
    invite: Option<Value>,
}

impl StaffBody {
    /// The fields kept, with `invite` (`{ role }`) when one was asked for.
    #[must_use]
    pub fn into_value(self) -> Value {
        let mut value = self.checked.into_value();
        if let (Some(invite), Some(map)) = (self.invite, value.as_object_mut()) {
            map.insert("invite".to_owned(), invite);
        }
        value
    }
}

/// The `invite` of a body: absent or `null` is none; an object may name a role.
fn invite_of(body: &Value) -> Result<Option<Value>, ApiError> {
    match body.get("invite") {
        None => Ok(None),
        Some(Value::Null) => Ok(Some(Value::Null)),
        Some(Value::Object(map)) => match map.get("role") {
            None => Ok(Some(serde_json::json!({}))),
            Some(Value::Null) => Ok(Some(serde_json::json!({"role": null}))),
            Some(Value::String(role)) if validator_length(role) <= 40 => {
                Ok(Some(serde_json::json!({"role": role})))
            }
            Some(_) => Err(ApiError::invalid(
                "role must be shorter than or equal to 40 characters",
            )),
        },
        Some(_) => Err(ApiError::invalid("invite must be an object")),
    }
}

/// A member of staff to add (`StaffBody`), or with `creating` false the changes to one
/// (`StaffChanges`: every field optional).
///
/// # Errors
///
/// The sentence of the first field that is wrong.
pub fn staff_body(body: &Value, creating: bool) -> Result<StaffBody, ApiError> {
    let checked = check(body, if creating { &CREATE } else { &CHANGE })?;
    Ok(StaffBody {
        checked,
        invite: invite_of(body)?,
    })
}

/// The role of an invitation (`StaffRoleBody`).
///
/// # Errors
///
/// The sentence of the field that is wrong.
pub fn role_body(body: &Value) -> Result<Checked, ApiError> {
    check(body, &[("role", Rule::Declared(&ROLE_FIELD))])
}

/// The rows of an import and whether to only check them (`StaffImportBody`).
///
/// # Errors
///
/// The sentence of the first field that is wrong.
pub fn import_body(body: &Value) -> Result<ImportRun, ApiError> {
    let empty = serde_json::Map::new();
    let map = match body {
        Value::Object(map) => map,
        Value::Null => &empty,
        _ => {
            import_rows(&empty)?;
            return Err(ApiError::invalid("Validation failed (object is expected)"));
        }
    };
    import_rows(map)?;
    for name in ["dryRun", "repeat"] {
        if !matches!(map.get(name), None | Some(Value::Null | Value::Bool(_))) {
            return Err(ApiError::invalid(format!("{name} must be a boolean value")));
        }
    }
    let flag = |name: &str| map.get(name).and_then(Value::as_bool).unwrap_or_default();
    Ok(ImportRun {
        dry_run: flag("dryRun"),
        repeat: flag("repeat"),
        rows: map.get("rows").cloned().unwrap_or(Value::Null),
    })
}

/// `rows`: judged from the last decorator written to the first (`@ArrayMaxSize`, `@ArrayNotEmpty`,
/// `@IsArray`).
fn import_rows(map: &serde_json::Map<String, Value>) -> Result<(), ApiError> {
    let Some(Value::Array(rows)) = map.get("rows") else {
        return Err(ApiError::invalid("Import at most 10000 rows at a time."));
    };
    if rows.len() > 10_000 {
        return Err(ApiError::invalid("Import at most 10000 rows at a time."));
    }
    if rows.is_empty() {
        return Err(ApiError::invalid("There are no rows to import."));
    }
    Ok(())
}

/// An import request: the rows as sent, and how far it goes.
#[derive(Debug)]
pub struct ImportRun {
    /// Check and report, write nothing.
    pub dry_run: bool,
    /// Add a file again that was added before.
    pub repeat: bool,
    /// The rows exactly as they were sent.
    pub rows: Value,
}

const LIST_RULES: [(&str, Rule); 6] = [
    ("category", Rule::Text(20)),
    ("status", Rule::Text(20)),
    ("sort", Rule::Text(40)),
    PAGE_RULES[0],
    PAGE_RULES[1],
    SEARCH_RULE,
];

/// The register's query string (`StaffQueryDto`).
///
/// # Errors
///
/// The sentence of the first parameter that is wrong.
pub fn list_query(params: &Params) -> Result<Checked, ApiError> {
    check(&query_object(params), &LIST_RULES)
}

/// The values of a record's fields, read as people write them. A field not mentioned is `None`.
#[allow(clippy::option_option)] // PATCH tells absent, cleared and given apart
#[derive(Debug, Default)]
pub(super) struct Values {
    pub(super) first_name: Option<String>,
    pub(super) last_name: Option<String>,
    pub(super) employee_id: Option<Option<String>>,
    pub(super) category: Option<&'static str>,
    pub(super) designation: Option<String>,
    pub(super) department: Option<String>,
    pub(super) gender: Option<Option<&'static str>>,
    pub(super) date_of_birth: Option<Option<String>>,
    pub(super) joined_on: Option<Option<String>>,
    pub(super) phone: Option<String>,
    pub(super) email: Option<String>,
    pub(super) address: Option<String>,
    pub(super) qualification: Option<String>,
    pub(super) status: Option<&'static str>,
}

impl Values {
    /// Whether the request changed nothing.
    pub(super) fn is_empty(&self) -> bool {
        self.first_name.is_none()
            && self.last_name.is_none()
            && self.employee_id.is_none()
            && self.category.is_none()
            && self.designation.is_none()
            && self.department.is_none()
            && self.gender.is_none()
            && self.date_of_birth.is_none()
            && self.joined_on.is_none()
            && self.phone.is_none()
            && self.email.is_none()
            && self.address.is_none()
            && self.qualification.is_none()
            && self.status.is_none()
    }
}

/// A text field cleaned and cut; `null` reads as nothing.
fn cleaned(field: &Field<'_>, max: usize) -> Option<String> {
    match field {
        Field::Missing => None,
        Field::Null => Some(String::new()),
        Field::Set(value) => Some(clean_text(value.as_str().unwrap_or_default(), max)),
    }
}

fn word(
    field: &Field<'_>,
    read: fn(&str) -> WordOf,
    unknown: &str,
    blank: &str,
    creating: bool,
) -> Result<Option<&'static str>, ApiError> {
    let text = match field {
        Field::Missing => return Ok(None),
        Field::Null => "",
        Field::Set(value) => value.as_str().unwrap_or_default(),
    };
    match read(text) {
        Err(()) => Err(ApiError::invalid(unknown.to_owned())),
        Ok(None) if creating => Ok(None),
        Ok(None) => Err(ApiError::invalid(blank.to_owned())),
        Ok(Some(found)) => Ok(Some(found)),
    }
}

/// What `domain_campus::staff` answers for a word.
pub(super) type WordOf = domain_campus::staff::Word<&'static str>;

#[allow(clippy::option_option)] // absent, cleared and given
fn date(field: &Field<'_>, year: i64) -> Result<Option<Option<String>>, ApiError> {
    let text = match field {
        Field::Missing => return Ok(None),
        Field::Null => "",
        Field::Set(value) => value.as_str().unwrap_or_default(),
    };
    match parse_date(text, year) {
        Reading::Blank => Ok(Some(None)),
        Reading::Value(day) => Ok(Some(Some(day))),
        Reading::Unreadable => Err(ApiError::invalid("Enter a valid date.")),
    }
}

/// Reads the fields of a request. On a create the blank ones are kept so the defaults apply; on
/// an update only the fields present are returned. `year` bounds the dates at next year.
///
/// # Errors
///
/// The sentence for the first field that is filled in but not understood.
pub(super) fn read_values(
    checked: &Checked,
    creating: bool,
    year: i64,
) -> Result<Values, ApiError> {
    let mut values = Values {
        first_name: cleaned(&checked.field("firstName"), 80),
        last_name: cleaned(&checked.field("lastName"), 80),
        employee_id: cleaned(&checked.field("employeeId"), 40)
            .map(|id| Some(id).filter(|i| !i.is_empty())),
        designation: cleaned(&checked.field("designation"), 80),
        department: cleaned(&checked.field("department"), 80),
        address: cleaned(&checked.field("address"), 500),
        qualification: cleaned(&checked.field("qualification"), 160),
        ..Values::default()
    };
    values.category = word(
        &checked.field("category"),
        parse_category,
        "Type of work must be teaching, administrative or support.",
        "Choose the type of work.",
        creating,
    )?;
    values.status = word(
        &checked.field("status"),
        parse_status,
        "Status must be active, on leave or left.",
        "Choose a status.",
        creating,
    )?;
    values.gender = match checked.field("gender") {
        Field::Missing => None,
        Field::Null => Some(None),
        Field::Set(value) => Some(
            parse_gender(value.as_str().unwrap_or_default())
                .map_err(|()| ApiError::invalid("Gender must be male, female or other."))?,
        ),
    };
    values.date_of_birth = date(&checked.field("dateOfBirth"), year)?;
    values.joined_on = date(&checked.field("joinedOn"), year)?;
    values.phone = match checked.field("phone") {
        Field::Missing => None,
        Field::Null => Some(String::new()),
        Field::Set(value) => Some(match parse_phone(value.as_str().unwrap_or_default()) {
            Reading::Blank => String::new(),
            Reading::Value(phone) => phone,
            Reading::Unreadable => return Err(ApiError::invalid("Enter a valid phone number.")),
        }),
    };
    values.email = match checked.field("email") {
        Field::Missing => None,
        Field::Null => Some(String::new()),
        Field::Set(value) => Some(match parse_email(value.as_str().unwrap_or_default()) {
            Reading::Blank => String::new(),
            Reading::Value(email) => email,
            Reading::Unreadable => return Err(ApiError::invalid("Enter a valid email address.")),
        }),
    };
    Ok(values)
}

impl StaffBody {
    /// The fields the body kept.
    #[must_use]
    pub(super) const fn checked(&self) -> &Checked {
        &self.checked
    }

    /// The invitation the body asked for: `None` when it asked for none, else the role it named.
    #[must_use]
    #[allow(clippy::option_option)] // no invitation, one without a role, one with
    pub(super) fn invite(&self) -> Option<Option<&str>> {
        self.invite
            .as_ref()
            .filter(|invite| !invite.is_null())
            .map(|invite| invite.get("role").and_then(Value::as_str))
    }
}
