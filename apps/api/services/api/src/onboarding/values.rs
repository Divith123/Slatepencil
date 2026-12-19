//! The columns the wizard's answers fill: every answer cut to the length its column keeps, and
//! each logo stored.

use api_contract::ApiError;
use domain_academic::years::working_week_of;
use domain_core::calendar::read_date_format;
use domain_core::text::is_js_space;
use domain_institution::{
    files::read_image_data_url,
    workspace::{PLAN_IDS, read_kind, sanitize_registration, str_of, subdomain_of},
};
use serde_json::{Map, Value, json};
use uuid::Uuid;

use super::address::can_parse_web_address;
use crate::storage::{Failure, Objects};

/// The four pictures an institution may have, with the folder each is kept in.
const LOGOS: [(&str, &str); 4] = [
    ("institutionLogo", "institution"),
    ("loginLogo", "login"),
    ("reportCardLogo", "report-card"),
    ("certificateHeader", "certificate"),
];

/// What goes into the `workspace` row.
#[derive(Debug)]
pub(super) struct Values {
    pub columns: Vec<(&'static str, Column)>,
    pub subdomain: String,
    /// Keys of the pictures stored for this request, to take back if the row is not written.
    pub stored: Vec<String>,
}

/// One column's value.
#[derive(Debug, Clone)]
pub(super) enum Column {
    Text(String),
    Flag(bool),
    MaybeFlag(Option<bool>),
    Json(Value),
}

fn section<'a>(payload: &'a Map<String, Value>, name: &str) -> Option<&'a Map<String, Value>> {
    payload.get(name).and_then(Value::as_object)
}

fn text(section: Option<&Map<String, Value>>, name: &str, max: usize) -> String {
    str_of(section.and_then(|s| s.get(name)), max)
}

fn or(value: String, fallback: &str) -> String {
    if value.is_empty() {
        fallback.to_owned()
    } else {
        value
    }
}

/// Stores one logo that arrived as a data URL, or keeps the address it arrived as.
async fn logo(
    objects: &Objects,
    user_id: &str,
    folder: &str,
    value: Option<&Value>,
    stored: &mut Vec<String>,
) -> Result<Value, Failure> {
    let Some(text) = value.and_then(Value::as_str).filter(|t| !t.is_empty()) else {
        return Ok(Value::Null);
    };
    if text.starts_with("data:") {
        let image = read_image_data_url(text).map_err(ApiError::invalid)?;
        if !objects.configured() {
            return Ok(Value::String(text.to_owned()));
        }
        let key = format!(
            "workspaces/{user_id}/{folder}/{}.{}",
            Uuid::new_v4(),
            image.extension
        );
        objects
            .put(
                &key,
                image.bytes,
                &image.content_type,
                image.extension == "svg",
            )
            .await
            .map_err(|_| {
                tracing::error!("the object store refused a logo");
                ApiError::Internal
            })?;
        let url = objects.public_url(&key);
        stored.push(key);
        return Ok(Value::String(url));
    }
    if can_parse_web_address(text) {
        Ok(Value::String(text.to_owned()))
    } else {
        Err(ApiError::invalid("A logo must be an uploaded picture.").into())
    }
}

type Columns = Vec<(&'static str, Column)>;

/// The six sections of the wizard's answers.
struct Sections<'a> {
    identity: Option<&'a Map<String, Value>>,
    location: Option<&'a Map<String, Value>>,
    people: Option<&'a Map<String, Value>>,
    configuration: Option<&'a Map<String, Value>>,
    branding: Option<&'a Map<String, Value>>,
    plan: Option<&'a Map<String, Value>>,
}

fn field<'a>(section: Option<&'a Map<String, Value>>, name: &str) -> Option<&'a Value> {
    section.and_then(|s| s.get(name))
}

fn trimmed(value: &str) -> String {
    value.trim_matches(is_js_space).to_owned()
}

fn identity_columns(identity: Option<&Map<String, Value>>) -> Columns {
    let kind_type = text(identity, "type", 20);
    let kind = field(identity, "kind").and_then(Value::as_str);
    let registration =
        sanitize_registration(field(identity, "registration").unwrap_or(&Value::Null));
    vec![
        ("name", Column::Text(trimmed(&text(identity, "name", 120)))),
        ("code", Column::Text(text(identity, "code", 20))),
        ("type", Column::Text(kind_type.clone())),
        ("other_type", Column::Text(text(identity, "otherType", 60))),
        (
            "institution_kind",
            Column::Text(read_kind(&kind_type, kind)),
        ),
        (
            "affiliation_board",
            Column::Text(text(identity, "affiliationBoard", 120)),
        ),
        (
            "affiliation_number",
            Column::Text(text(identity, "affiliationNumber", 60)),
        ),
        (
            "registration_number",
            Column::Text(text(identity, "registrationNumber", 60)),
        ),
        (
            "establishment_year",
            Column::Text(text(identity, "establishmentYear", 4)),
        ),
        (
            "registration",
            Column::Json(serde_json::to_value(registration).unwrap_or(Value::Null)),
        ),
        ("subdomain", Column::Text(subdomain_of(identity))),
    ]
}

fn location_columns(location: Option<&Map<String, Value>>) -> Columns {
    vec![
        (
            "country_code",
            Column::Text(text(location, "countryCode", 8)),
        ),
        ("country", Column::Text(text(location, "country", 120))),
        ("state_code", Column::Text(text(location, "stateCode", 40))),
        ("state", Column::Text(text(location, "state", 120))),
        ("city_id", Column::Text(text(location, "cityId", 40))),
        ("city", Column::Text(text(location, "city", 120))),
        ("pin_code", Column::Text(text(location, "pinCode", 20))),
        (
            "postal_exists",
            Column::MaybeFlag(field(location, "postalExists").and_then(Value::as_bool)),
        ),
        ("address", Column::Text(text(location, "address", 240))),
    ]
}

fn people_columns(people: Option<&Map<String, Value>>) -> Columns {
    vec![
        (
            "principal_name",
            Column::Text(text(people, "principalName", 80)),
        ),
        (
            "correspondent_name",
            Column::Text(text(people, "correspondentName", 80)),
        ),
        (
            "admin_contact",
            Column::Text(text(people, "adminContact", 80)),
        ),
        (
            "finance_contact",
            Column::Text(text(people, "financeContact", 80)),
        ),
        ("phone", Column::Text(text(people, "phone", 40))),
        ("contact_email", Column::Text(text(people, "email", 254))),
        ("website", Column::Text(text(people, "website", 200))),
    ]
}

fn configuration_columns(configuration: Option<&Map<String, Value>>) -> Columns {
    let date_format = read_date_format(field(configuration, "dateFormat").and_then(Value::as_str));
    vec![
        (
            "language",
            Column::Text(or(text(configuration, "language", 16), "en")),
        ),
        (
            "timezone",
            Column::Text(or(text(configuration, "timezone", 80), "UTC")),
        ),
        ("date_format", Column::Text(date_format.as_str().to_owned())),
        (
            "currency",
            Column::Text(or(text(configuration, "currency", 8), "USD")),
        ),
        (
            "working_week",
            Column::Json(json!(working_week_of(field(configuration, "workingWeek")))),
        ),
        (
            "saturday_off",
            Column::Text(or(text(configuration, "saturdayOff", 24), "none")),
        ),
        (
            "start_time",
            Column::Text(or(text(configuration, "startTime", 8), "08:00")),
        ),
        (
            "end_time",
            Column::Text(or(text(configuration, "endTime", 8), "16:00")),
        ),
        (
            "absence_alerts",
            Column::Flag(field(configuration, "absenceAlerts") == Some(&Value::Bool(true))),
        ),
    ]
}

fn plan_columns(plan: Option<&Map<String, Value>>) -> Columns {
    let plan_id = text(plan, "planId", 20);
    vec![
        (
            "plan_id",
            Column::Text(if PLAN_IDS.contains(&plan_id.as_str()) {
                plan_id
            } else {
                "free".to_owned()
            }),
        ),
        (
            "billing_cycle",
            Column::Text(or(text(plan, "billingCycle", 20), "monthly")),
        ),
        (
            "promo_code",
            Column::Text(trimmed(&text(plan, "promoCode", 20))),
        ),
    ]
}

/// Stores each logo; a failure takes back the ones already stored.
async fn branding_column(
    objects: &Objects,
    user_id: &str,
    branding: Option<&Map<String, Value>>,
    stored: &mut Vec<String>,
) -> Result<Column, Failure> {
    let mut logos = Map::new();
    for (name, folder) in LOGOS {
        match logo(objects, user_id, folder, field(branding, name), stored).await {
            Ok(value) => {
                logos.insert(name.to_owned(), value);
            }
            Err(failure) => {
                objects.delete(stored).await;
                return Err(failure);
            }
        }
    }
    Ok(Column::Json(json!({
        "institutionLogo": logos.get("institutionLogo"),
        "loginLogo": logos.get("loginLogo"),
        "primaryColor": text(branding, "primaryColor", 16),
        "reportCardLogo": logos.get("reportCardLogo"),
        "certificateHeader": logos.get("certificateHeader"),
    })))
}

/// The columns for a payload that has passed [`super::input::workspace_body`] and validation.
pub(super) async fn values(
    objects: &Objects,
    user_id: &str,
    payload: &Map<String, Value>,
) -> Result<Values, Failure> {
    let sections = Sections {
        identity: section(payload, "identity"),
        location: section(payload, "location"),
        people: section(payload, "people"),
        configuration: section(payload, "configuration"),
        branding: section(payload, "branding"),
        plan: section(payload, "plan"),
    };
    let mut stored = Vec::new();
    let branding = branding_column(objects, user_id, sections.branding, &mut stored).await?;
    let mut columns = identity_columns(sections.identity);
    columns.extend(location_columns(sections.location));
    columns.extend(people_columns(sections.people));
    columns.extend(configuration_columns(sections.configuration));
    columns.push(("branding", branding));
    columns.extend(plan_columns(sections.plan));
    Ok(Values {
        columns,
        subdomain: subdomain_of(sections.identity),
        stored,
    })
}
