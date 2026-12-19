//! The sources the calendar reads, one function each, and the permission each layer asks for.

use authz::roles::can;
use domain_core::money::format_money;
use sqlx::{FromRow, PgConnection};

use super::view::CalendarItem;
use crate::extract::access::Access;

fn base(key: String, layer: &'static str, title: String, start: String) -> CalendarItem {
    CalendarItem {
        key,
        layer,
        kind: "event".to_owned(),
        title,
        end_date: start.clone(),
        start_date: start,
        start_time: None,
        end_time: None,
        location: String::new(),
        audience: "everyone",
        description: String::new(),
        href: None,
        detail: String::new(),
        can_edit: false,
    }
}

/// The permission each layer asks for; tasks are the person's own, so they ask for none.
pub(super) const LAYERS: [(&str, Option<&str>); 5] = [
    ("school", Some("calendar.view")),
    ("terms", Some("calendar.view")),
    ("exams", Some("exams.view")),
    ("fees", Some("fees.view")),
    ("tasks", None),
];

pub(super) async fn school(
    conn: &mut PgConnection,
    workspace: &str,
    from: &str,
    to: &str,
    editable: bool,
) -> Result<Vec<CalendarItem>, sqlx::Error> {
    #[derive(FromRow)]
    struct Row {
        id: String,
        title: String,
        event_type: String,
        start_date: String,
        end_date: String,
        start_time: Option<String>,
        end_time: Option<String>,
        location: String,
        audience: String,
        description: String,
        created_by_name: String,
        locked: bool,
    }
    let rows: Vec<Row> = sqlx::query_as(
        "select e.id, e.title, e.event_type, e.start_date::text as start_date, e.end_date::text as end_date, e.start_time, e.end_time,
                e.location, e.audience, e.description, e.created_by_name, (y.closed_at is not null and y.reopened_at is null) as locked
           from academic_calendar_event e join academic_year y on y.id = e.academic_year_id
          where y.workspace_id = $1 and e.start_date <= $3::date and e.end_date >= $2::date",
    )
    .bind(workspace)
    .bind(from)
    .bind(to)
    .fetch_all(conn)
    .await?;
    Ok(rows
        .into_iter()
        .map(|r| {
            let mut item = base(format!("school:{}", r.id), "school", r.title, r.start_date);
            item.kind = r.event_type;
            item.end_date = r.end_date;
            item.start_time = r.start_time;
            item.end_time = r.end_time;
            item.location = r.location;
            item.audience = if r.audience == "staff" {
                "staff"
            } else {
                "everyone"
            };
            item.description = r.description;
            if !r.created_by_name.is_empty() {
                item.detail = format!("Added by {}", r.created_by_name);
            }
            item.can_edit = editable && !r.locked;
            item
        })
        .collect())
}

/// A term shows as its first and last day, so a month view is not covered by one long bar.
pub(super) async fn terms(
    conn: &mut PgConnection,
    workspace: &str,
    from: &str,
    to: &str,
) -> Result<Vec<CalendarItem>, sqlx::Error> {
    let rows: Vec<(String, String, String, String, String, String)> = sqlx::query_as(
        "select p.id, p.name, p.academic_year_id, p.start_date::text, p.end_date::text, y.name
           from academic_period p join academic_year y on y.id = p.academic_year_id
          where y.workspace_id = $1 and p.start_date <= $3::date and p.end_date >= $2::date",
    )
    .bind(workspace)
    .bind(from)
    .bind(to)
    .fetch_all(conn)
    .await?;
    let mut out = Vec::new();
    for (id, name, year_id, start, end, year_name) in rows {
        let href = format!("/settings/academic-years/{year_id}");
        if start.as_str() >= from {
            let mut item = base(
                format!("terms:{id}:start"),
                "terms",
                format!("{name} begins"),
                start,
            );
            item.href = Some(href.clone());
            item.detail.clone_from(&year_name);
            out.push(item);
        }
        if end.as_str() <= to {
            let mut item = base(
                format!("terms:{id}:end"),
                "terms",
                format!("{name} ends"),
                end,
            );
            "event".clone_into(&mut item.kind);
            item.href = Some(href);
            item.detail = year_name;
            out.push(item);
        }
    }
    Ok(out)
}

pub(super) async fn exams(
    conn: &mut PgConnection,
    workspace: &str,
    from: &str,
    to: &str,
) -> Result<Vec<CalendarItem>, sqlx::Error> {
    let rows: Vec<(String, String, String, String, String, String)> = sqlx::query_as(
        "select p.id, x.id, x.name, p.exam_date::text, s.name, c.name
           from exam_paper p join exam x on x.id = p.exam_id join subject s on s.id = p.subject_id join school_class c on c.id = x.class_id
          where x.workspace_id = $1 and p.exam_date >= $2::date and p.exam_date <= $3::date",
    )
    .bind(workspace)
    .bind(from)
    .bind(to)
    .fetch_all(conn)
    .await?;
    Ok(rows
        .into_iter()
        .map(|(paper, exam, exam_name, date, subject, class)| {
            let mut item = base(format!("exams:{paper}"), "exams", subject, date);
            "exam".clone_into(&mut item.kind);
            item.href = Some(format!("/exams/{exam}"));
            item.detail = format!("{exam_name} \u{b7} {class}");
            item
        })
        .collect())
}

/// A fee line's due day, once per line: the people owing it are on the Fees page.
pub(super) async fn fees(
    conn: &mut PgConnection,
    workspace: &str,
    from: &str,
    to: &str,
) -> Result<Vec<CalendarItem>, sqlx::Error> {
    let rows: Vec<(String, String, i64, String, Option<String>, String)> = sqlx::query_as(
        "select f.id, f.name, f.amount, f.due_date::text, c.name, w.currency
           from fee_item f join workspace w on w.id = f.workspace_id left join school_class c on c.id = f.class_id
          where f.workspace_id = $1 and f.due_date >= $2::date and f.due_date <= $3::date",
    )
    .bind(workspace)
    .bind(from)
    .bind(to)
    .fetch_all(conn)
    .await?;
    Ok(rows
        .into_iter()
        .map(|(id, name, amount, due, class, currency)| {
            let mut item = base(format!("fees:{id}"), "fees", format!("{name} due"), due);
            item.href = Some("/fees".to_owned());
            item.detail = format!(
                "{} \u{b7} {}",
                format_money(amount, &currency),
                class.as_deref().unwrap_or("Everyone")
            );
            item
        })
        .collect())
}

pub(super) async fn tasks(
    conn: &mut PgConnection,
    access: &Access,
    from: &str,
    to: &str,
) -> Result<Vec<CalendarItem>, sqlx::Error> {
    let types: Vec<&str> = [
        ("student", "students.view"),
        ("staff", "staff.view"),
        ("applicant", "admissions.view"),
    ]
    .into_iter()
    .filter(|(_, permission)| can(&access.role, permission))
    .map(|(kind, _)| kind)
    .collect();
    if types.is_empty() {
        return Ok(Vec::new());
    }
    let rows: Vec<(String, String, String, String, String)> = sqlx::query_as(
        "select id, title, due_on::text, target_type, target_id from record_task
          where workspace_id = $1 and assignee_id = $2 and status <> 'done' and target_type = any($3)
            and due_on between $4::date and $5::date",
    )
    .bind(&access.workspace_id)
    .bind(&access.member_id)
    .bind(&types)
    .bind(from)
    .bind(to)
    .fetch_all(conn)
    .await?;
    Ok(rows
        .into_iter()
        .map(|(id, title, due, kind, target)| {
            let mut item = base(format!("tasks:{id}"), "tasks", title, due);
            item.audience = "staff";
            item.href = Some(match kind.as_str() {
                "student" => format!("/students/{target}"),
                "staff" => format!("/staff/{target}"),
                "applicant" => format!("/admissions/{target}"),
                _ => "/my-tasks".to_owned(),
            });
            "Your task".clone_into(&mut item.detail);
            item
        })
        .collect())
}
