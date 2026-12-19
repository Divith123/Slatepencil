//! What a certificate says about its holder, read from their record when it is drawn up.

use domain_core::names::full_name;
use domain_institution::certificates::{Values, long_date};
use sqlx::{FromRow, PgConnection};

/// What a certificate says about its holder.
#[derive(Debug)]
pub(in crate::certificates) struct Holder {
    pub(in crate::certificates) id: String,
    pub(in crate::certificates) name: String,
    /// Where they are now, or for someone who left, where they were last.
    pub(in crate::certificates) class_name: String,
    pub(in crate::certificates) values: Values,
}

#[derive(FromRow)]
struct Found {
    id: String,
    first_name: String,
    last_name: String,
    admission_number: Option<String>,
    date_of_birth: Option<String>,
    admission_date: Option<String>,
    class_name: Option<String>,
    section_name: Option<String>,
    institution: String,
}

#[derive(FromRow)]
#[allow(clippy::struct_field_names)] // the columns of `student_year`, as read
struct Placement {
    class_name: String,
    section_name: String,
    year_name: String,
}

/// `Class 6 · A`, the way a placement is written everywhere else.
fn placement_of(class_name: &str, section_name: &str) -> String {
    [class_name, section_name]
        .into_iter()
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join(" · ")
}

/// The facts of one person's record a certificate can use: their name, number, birthday and
/// placement, the year, their first guardian and the institution. Someone in a class now is
/// described by this year; someone who left, by the last year they were here. A fact the record
/// does not hold is left out, so the certificate can say what is missing.
///
/// # Errors
///
/// The database error.
pub(in crate::certificates) async fn holder_of(
    conn: &mut PgConnection,
    workspace: &str,
    student: &str,
) -> Result<Option<Holder>, sqlx::Error> {
    let found: Option<Found> = sqlx::query_as(
        "select s.id, s.first_name, s.last_name, s.admission_number, s.date_of_birth::text as date_of_birth,
                s.admission_date::text as admission_date, c.name as class_name, sec.name as section_name,
                w.name as institution
           from student s
           join workspace w on w.id = s.workspace_id
           left join school_class c on c.id = s.class_id
           left join class_section sec on sec.id = s.section_id
          where s.id = $1 and s.workspace_id = $2",
    )
    .bind(student)
    .bind(workspace)
    .fetch_optional(&mut *conn)
    .await?;
    let Some(found) = found else {
        return Ok(None);
    };
    let placed: Placement = if let Some(class) = &found.class_name {
        let year: Option<String> = sqlx::query_scalar(
            "select name from academic_year where workspace_id = $1 and status = 'current' limit 1",
        )
        .bind(workspace)
        .fetch_optional(&mut *conn)
        .await?;
        Placement {
            class_name: class.clone(),
            section_name: found.section_name.clone().unwrap_or_default(),
            year_name: year.unwrap_or_default(),
        }
    } else {
        sqlx::query_as(
            "select y.class_name, y.section_name, a.name as year_name
               from student_year y join academic_year a on a.id = y.academic_year_id
              where y.student_id = $1 and y.workspace_id = $2
              order by a.end_date desc limit 1",
        )
        .bind(student)
        .bind(workspace)
        .fetch_optional(&mut *conn)
        .await?
        .unwrap_or(Placement {
            class_name: String::new(),
            section_name: String::new(),
            year_name: String::new(),
        })
    };
    let guardian: Option<String> = sqlx::query_scalar(
        "select name from guardian where student_id = $1 order by is_primary desc, created_at limit 1",
    )
    .bind(student)
    .fetch_optional(conn)
    .await?;
    let group = placement_of(&placed.class_name, &placed.section_name);
    let name = full_name(&found.first_name, Some(&found.last_name));
    let mut values = Values::default();
    values.set("name", name.as_str());
    values.set_some("idNumber", found.admission_number);
    values.set_some("dateOfBirth", found.date_of_birth.map(|d| long_date(&d)));
    if !group.is_empty() {
        values.set("group", group.as_str());
    }
    values.set_some("joinedOn", found.admission_date.map(|d| long_date(&d)));
    if !placed.year_name.is_empty() {
        values.set("academicYear", placed.year_name.as_str());
    }
    values.set_some("guardianName", guardian);
    values.set("institution", found.institution);
    Ok(Some(Holder {
        id: found.id,
        name,
        class_name: group,
        values,
    }))
}
