//! How a row of the roster becomes the `OneRoster` record a client reads.

use serde_json::{Value, json};
use sqlx::{Row, postgres::PgRow};

use super::sources::Source;

fn reference(base: &str, path: &str, kind: &str, id: &str) -> Value {
    json!({"href": format!("{base}/{path}/{id}"), "sourcedId": id, "type": kind})
}

/// Splits a person's one name into the given and family names a roster carries.
fn split_name(name: &str) -> (String, String) {
    let words: Vec<&str> = name
        .split(domain_core::text::is_js_space)
        .filter(|w| !w.is_empty())
        .collect();
    match words.split_last() {
        Some((last, rest)) if !rest.is_empty() => (rest.join(" "), (*last).to_owned()),
        _ => (
            words.first().copied().unwrap_or_default().to_owned(),
            String::new(),
        ),
    }
}

fn text(row: &PgRow, column: &str) -> Result<String, sqlx::Error> {
    row.try_get(column)
}

fn maybe(row: &PgRow, column: &str) -> Result<Option<String>, sqlx::Error> {
    row.try_get(column)
}

fn year_of(day: &str) -> String {
    day.chars().take(4).collect()
}

/// What every kind of record shares while it is being shaped.
struct Ctx<'a> {
    row: &'a PgRow,
    id: String,
    updated: String,
    base: &'a str,
    org: Value,
}

pub(super) fn shape(
    source: Source,
    row: &PgRow,
    workspace: &str,
    base: &str,
) -> Result<Value, sqlx::Error> {
    let cx = Ctx {
        row,
        id: text(row, "id")?,
        updated: text(row, "updated")?,
        base,
        org: reference(base, "orgs", "org", workspace),
    };
    match source {
        Source::Organisations => organisation(&cx),
        Source::Classes => class(&cx),
        Source::Years => year(&cx),
        Source::Periods => period(&cx),
        Source::Students => student(&cx),
        Source::Guardians => guardian(&cx),
        Source::Staff { .. } => staff(&cx),
        Source::Enrollments => enrollment(&cx),
    }
}

fn organisation(cx: &Ctx<'_>) -> Result<Value, sqlx::Error> {
    Ok(json!({
        "sourcedId": cx.id, "status": "active", "dateLastModified": cx.updated,
        "name": text(cx.row, "name")?, "type": "school", "identifier": text(cx.row, "code")?,
        "parent": null, "children": [],
    }))
}

fn class(cx: &Ctx<'_>) -> Result<Value, sqlx::Error> {
    let name = text(cx.row, "name")?;
    Ok(json!({
        "sourcedId": cx.id, "status": "active", "dateLastModified": cx.updated,
        "title": name, "classCode": name, "classType": "homeroom", "location": null,
        "grades": [], "subjects": [], "school": cx.org, "terms": [],
    }))
}

fn year(cx: &Ctx<'_>) -> Result<Value, sqlx::Error> {
    Ok(json!({
        "sourcedId": cx.id, "status": "active", "dateLastModified": cx.updated,
        "title": text(cx.row, "name")?, "type": "schoolYear",
        "startDate": text(cx.row, "start_date")?, "endDate": text(cx.row, "end_date")?,
        "parent": null, "schoolYear": year_of(&text(cx.row, "end_date")?),
    }))
}

fn period(cx: &Ctx<'_>) -> Result<Value, sqlx::Error> {
    let kind = match text(cx.row, "kind")?.as_str() {
        "semester" => "semester",
        "quarter" => "gradingPeriod",
        _ => "term",
    };
    Ok(json!({
        "sourcedId": cx.id, "status": "active", "dateLastModified": cx.updated,
        "title": text(cx.row, "name")?, "type": kind,
        "startDate": text(cx.row, "start_date")?, "endDate": text(cx.row, "end_date")?,
        "parent": reference(cx.base, "academicSessions", "academicSession", &text(cx.row, "year_id")?),
        "schoolYear": year_of(&text(cx.row, "year_end")?),
    }))
}

fn student(cx: &Ctx<'_>) -> Result<Value, sqlx::Error> {
    let active = text(cx.row, "status")? == "active";
    let number = maybe(cx.row, "admission_number")?;
    Ok(json!({
        "sourcedId": cx.id, "status": if active { "active" } else { "tobedeleted" },
        "dateLastModified": cx.updated, "enabledUser": active,
        "username": number.clone().unwrap_or_else(|| cx.id.clone()), "userIds": [],
        "givenName": text(cx.row, "first_name")?, "familyName": text(cx.row, "last_name")?,
        "role": "student", "identifier": number.unwrap_or_default(), "email": "", "phone": "",
        "agents": [], "orgs": [cx.org], "grades": [],
    }))
}

fn guardian(cx: &Ctx<'_>) -> Result<Value, sqlx::Error> {
    let active = text(cx.row, "status")? == "active";
    let (given, family) = split_name(&text(cx.row, "name")?);
    Ok(json!({
        "sourcedId": cx.id, "status": if active { "active" } else { "tobedeleted" },
        "dateLastModified": cx.updated, "enabledUser": active, "username": cx.id, "userIds": [],
        "givenName": given, "familyName": family, "role": "guardian", "identifier": "",
        "email": text(cx.row, "email")?, "phone": text(cx.row, "phone")?,
        "agents": [reference(cx.base, "users", "user", &text(cx.row, "student_id")?)],
        "orgs": [cx.org], "grades": [],
    }))
}

fn staff(cx: &Ctx<'_>) -> Result<Value, sqlx::Error> {
    let left = text(cx.row, "status")? == "left";
    let teaching = text(cx.row, "category")? == "teaching";
    let number = maybe(cx.row, "employee_id")?;
    Ok(json!({
        "sourcedId": cx.id, "status": if left { "tobedeleted" } else { "active" },
        "dateLastModified": cx.updated, "enabledUser": !left,
        "username": number.clone().unwrap_or_else(|| cx.id.clone()), "userIds": [],
        "givenName": text(cx.row, "first_name")?, "familyName": text(cx.row, "last_name")?,
        "role": if teaching { "teacher" } else { "administrator" },
        "identifier": number.unwrap_or_default(),
        "email": text(cx.row, "email")?, "phone": text(cx.row, "phone")?,
        "agents": [], "orgs": [cx.org], "grades": [],
    }))
}

fn enrollment(cx: &Ctx<'_>) -> Result<Value, sqlx::Error> {
    let class = text(cx.row, "class_id")?;
    Ok(json!({
        "sourcedId": format!("{}:{class}", cx.id),
        "status": if text(cx.row, "status")? == "active" { "active" } else { "tobedeleted" },
        "dateLastModified": cx.updated, "role": "student", "primary": false,
        "user": reference(cx.base, "users", "user", &cx.id),
        "class": reference(cx.base, "classes", "class", &class),
        "school": cx.org, "beginDate": maybe(cx.row, "admission_date")?, "endDate": null,
    }))
}

#[cfg(test)]
mod tests {
    use super::split_name;

    #[test]
    fn a_name_is_split_at_its_last_word() {
        assert_eq!(
            split_name("Rita Kumar Rao"),
            ("Rita Kumar".into(), "Rao".into())
        );
        assert_eq!(split_name("  Rita  "), ("Rita".into(), String::new()));
        assert_eq!(split_name(""), (String::new(), String::new()));
    }
}
