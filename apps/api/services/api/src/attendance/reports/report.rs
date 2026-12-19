//! Attendance over a stretch of days: every student's record, and one student's history.

use api_contract::ApiError;
use axum::{Json, extract::State};
use domain_academic::{
    attendance::{Counts, attendance_percent},
    timetable::parse_iso_date,
};
use persistence::tenant::TenantTx;
use serde::Serialize;
use sqlx::FromRow;
use utoipa::ToSchema;

use crate::attendance::{input, model, policy::AttendanceView};
use crate::{
    error::AppError,
    extract::access::Permitted,
    http::pipe::Kept,
    http::{Page, PageBounds, Params, like_pattern, query_object},
    state::AppState,
};

/// How often one student was there over a period.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct AttendanceReportRow {
    /// The student.
    pub student_id: String,
    /// Given names.
    pub first_name: String,
    /// Family name.
    pub last_name: String,
    /// Admission number, if any.
    pub admission_number: Option<String>,
    /// Their class.
    pub class_name: Option<String>,
    /// Their section.
    pub section_name: Option<String>,
    /// Days present.
    pub present: i64,
    /// Days late.
    pub late: i64,
    /// Days absent.
    pub absent: i64,
    /// Days on leave.
    pub leave: i64,
    /// Days with any mark.
    pub marked: i64,
    /// The share of marked days they were there, as a whole percentage.
    pub percent: Option<i64>,
}

/// A page of the report.
#[derive(Debug, Serialize, ToSchema)]
pub struct AttendanceReport {
    /// The students on this page.
    pub rows: Vec<AttendanceReportRow>,
    /// How many match in all (0 for a page past the end).
    pub total: i64,
    /// The first day counted.
    pub from: String,
    /// The last day counted.
    pub to: String,
}

#[derive(FromRow)]
struct Row {
    student_id: String,
    first_name: String,
    last_name: String,
    admission_number: Option<String>,
    class_name: Option<String>,
    section_name: Option<String>,
    present: i64,
    late: i64,
    absent: i64,
    leave: i64,
    marked: i64,
    total: i64,
}

const ATTENDED: &str = "(count(*) filter (where r.status in ('present', 'late')))";

fn order_by(sort: &str) -> &'static str {
    match sort {
        "name" => "lower(s.first_name), lower(s.last_name), s.id",
        "absences" => {
            "count(*) filter (where r.status in ('absent', 'leave')) desc, lower(s.first_name), s.id"
        }
        _ => {
            "(count(*) filter (where r.status in ('present', 'late')))::float8 / nullif(count(r.id), 0) asc nulls last, lower(s.first_name), s.id"
        }
    }
}

/// How often each student was there over a period, searched, filtered and paged.
#[utoipa::path(
    get,
    path = "/v1/attendance/report",
    tag = "attendance",
    params(
        ("classId" = Option<String>, Query, description = "One class, or `none`"),
        ("from" = Option<String>, Query, description = "First day (default: the first of the month)"),
        ("to" = Option<String>, Query, description = "Last day (default: today)"),
        ("below" = Option<String>, Query, description = "Only students under this percentage"),
        ("sort" = Option<String>, Query, description = "attendance (default), absences or name"),
        ("q" = Option<String>, Query, description = "Part of a name or admission number"),
        ("limit" = Option<i64>, Query, description = "1 to 200, default 100"),
        ("offset" = Option<i64>, Query, description = "Rows to skip"),
    ),
    responses(
        (status = 200, body = AttendanceReport),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::attendance) async fn report(
    State(state): State<AppState>,
    access: Permitted<AttendanceView>,
    params: Params,
) -> Result<Json<AttendanceReport>, AppError> {
    let query = input::report_query(&query_object(&params))?;
    let ws = &access.workspace_id;
    let mut tx = TenantTx::begin(&state.pool, ws).await?;
    let conn = tx.conn();
    let clock = model::clock(conn, ws).await?;
    let to = query
        .text("to")
        .and_then(parse_iso_date)
        .map_or_else(|| clock.today.clone(), str::to_owned);
    let from = query.text("from").and_then(parse_iso_date).map_or_else(
        || format!("{}01", to.get(..8).unwrap_or_default()),
        str::to_owned,
    );
    if from > to {
        return Err(ApiError::invalid("The last day comes before the first.").into());
    }
    let rows = fetch(
        conn,
        ws,
        &query,
        (&from, &to),
        Page::read(
            params.get("limit"),
            params.get("offset"),
            PageBounds::default(),
        ),
    )
    .await?;
    let total = rows.first().map_or(0, |row| row.total);
    let rows = rows
        .into_iter()
        .map(|row| AttendanceReportRow {
            percent: attendance_percent(&Counts {
                present: row.present,
                late: row.late,
                absent: row.absent,
                leave: row.leave,
            }),
            student_id: row.student_id,
            first_name: row.first_name,
            last_name: row.last_name,
            admission_number: row.admission_number,
            class_name: row.class_name,
            section_name: row.section_name,
            present: row.present,
            late: row.late,
            absent: row.absent,
            leave: row.leave,
            marked: row.marked,
        })
        .collect();
    Ok(Json(AttendanceReport {
        rows,
        total,
        from,
        to,
    }))
}

/// The students of the report for a stretch of days, filtered, ordered and paged.
async fn fetch(
    conn: &mut sqlx::PgConnection,
    workspace: &str,
    query: &Kept,
    (from, to): (&str, &str),
    page: Page,
) -> Result<Vec<Row>, AppError> {
    let class = query.text("classId").filter(|id| !id.is_empty());
    let typed = query
        .text("q")
        .unwrap_or_default()
        .trim_matches(domain_core::text::is_js_space);
    let pattern =
        (!typed.is_empty()).then(|| like_pattern(&domain_core::text::cut_utf16(typed, 80)));
    let below = query
        .text("below")
        .filter(|text| !text.is_empty())
        .and_then(|text| {
            domain_core::text::js_number(text.trim_matches(domain_core::text::is_js_space))
        })
        .filter(|n| n.is_finite());
    Ok(sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select s.id as student_id, s.first_name, s.last_name, s.admission_number, c.name as class_name,
                sec.name as section_name,
                count(*) filter (where r.status = 'present') as present,
                count(*) filter (where r.status = 'late') as late,
                count(*) filter (where r.status = 'absent') as absent,
                count(*) filter (where r.status = 'leave') as leave,
                count(r.id) as marked, count(*) over () as total
           from student s
           left join attendance_record r on r.student_id = s.id and r.date >= $2::date and r.date <= $3::date
           left join school_class c on c.id = s.class_id
           left join class_section sec on sec.id = s.section_id
          where s.workspace_id = $1
            and ($4::text is null or ($4 = 'none' and s.class_id is null) or s.class_id = $4)
            and ($5::text is null or s.first_name ilike $5 or s.last_name ilike $5
                 or s.admission_number ilike $5 or (s.first_name || ' ' || s.last_name) ilike $5)
          group by s.id, c.name, sec.name
         having $6::float8 is null or (count(r.id) > 0 and 100 * {ATTENDED} < $6::float8 * count(r.id))
          order by {}
          limit $7 offset $8",
        order_by(query.text("sort").unwrap_or_default())
    )))
    .bind(workspace)
    .bind(from)
    .bind(to)
    .bind(class)
    .bind(&pattern)
    .bind(below)
    .bind(page.limit)
    .bind(page.offset)
    .fetch_all(conn)
    .await?)
}
