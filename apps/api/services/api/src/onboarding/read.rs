//! What is saved about an institution, as a person may see it.

use serde::Serialize;
use serde_json::Value;
use sqlx::PgConnection;
use utoipa::ToSchema;

/// `YYYY-MM-DD"T"HH24:MI:SS.MS"Z"`, how the legacy printed a timestamp (`toISOString`).
const ISO: &str = r#"'YYYY-MM-DD"T"HH24:MI:SS.MS"Z"'"#;

/// The saved institution: everything the wizard collected, without who founded it.
#[derive(Debug, Serialize, ToSchema)]
pub struct OnboardingSaved {
    /// The institution, or `null` when the person has none.
    #[schema(value_type = Option<Object>)]
    pub workspace: Option<Value>,
}

/// All columns of an institution as the staff see them (`serialize`).
fn staff_view() -> String {
    format!(
        "jsonb_build_object(
            'id', w.id, 'name', w.name, 'code', w.code, 'type', w.type, 'otherType', w.other_type,
            'affiliationBoard', w.affiliation_board, 'affiliationNumber', w.affiliation_number,
            'registrationNumber', w.registration_number, 'establishmentYear', w.establishment_year,
            'countryCode', w.country_code, 'country', w.country, 'stateCode', w.state_code,
            'state', w.state, 'cityId', w.city_id, 'city', w.city, 'pinCode', w.pin_code,
            'address', w.address, 'principalName', w.principal_name,
            'correspondentName', w.correspondent_name, 'adminContact', w.admin_contact,
            'financeContact', w.finance_contact, 'phone', w.phone, 'contactEmail', w.contact_email,
            'website', w.website, 'language', w.language, 'timezone', w.timezone,
            'dateFormat', w.date_format, 'currency', w.currency, 'workingWeek', w.working_week,
            'saturdayWorking', w.saturday_working, 'startTime', w.start_time, 'endTime', w.end_time,
            'branding', w.branding, 'planId', w.plan_id, 'billingCycle', w.billing_cycle,
            'createdAt', to_char(w.created_at, {ISO}), 'updatedAt', to_char(w.updated_at, {ISO}),
            'subdomain', w.subdomain, 'postalExists', w.postal_exists, 'promoCode', w.promo_code,
            'saturdayOff', w.saturday_off, 'setupSource', w.setup_source,
            'institutionKind', w.institution_kind, 'registration', w.registration,
            'absenceAlerts', w.absence_alerts
        )"
    )
}

/// What a parent may know of the school: how to reach it and how it keeps time, never its plan,
/// promo code or staff contacts.
const PARENT_VIEW: &str = "jsonb_build_object(
    'id', w.id, 'name', w.name, 'type', w.type, 'institutionKind', w.institution_kind,
    'countryCode', w.country_code, 'country', w.country, 'state', w.state, 'city', w.city,
    'pinCode', w.pin_code, 'address', w.address, 'phone', w.phone, 'contactEmail', w.contact_email,
    'website', w.website, 'language', w.language, 'timezone', w.timezone,
    'dateFormat', w.date_format, 'currency', w.currency, 'setupSource', w.setup_source,
    'branding', jsonb_build_object('institutionLogo', w.branding->'institutionLogo')
)";

/// The institution as the staff see it, or `None` when there is no such institution.
///
/// # Errors
///
/// The database error.
pub(super) async fn staff_json(
    conn: &mut PgConnection,
    workspace: &str,
) -> Result<Option<Value>, sqlx::Error> {
    sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
        "select {} from workspace w where w.id = $1",
        staff_view()
    )))
    .bind(workspace)
    .fetch_optional(conn)
    .await
}

/// The institution as a parent sees it.
///
/// # Errors
///
/// The database error.
pub(super) async fn parent_json(
    conn: &mut PgConnection,
    workspace: &str,
) -> Result<Option<Value>, sqlx::Error> {
    sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
        "select {PARENT_VIEW} from workspace w where w.id = $1"
    )))
    .bind(workspace)
    .fetch_optional(conn)
    .await
}
