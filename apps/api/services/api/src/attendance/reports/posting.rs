//! How well the school keeps up: the registers the last school days expected and never got.

use std::collections::{HashMap, HashSet};

use axum::{Json, extract::State};
use domain_core::calendar::add_days;
use persistence::tenant::TenantTx;
use serde::Serialize;
use sqlx::FromRow;
use utoipa::ToSchema;

use crate::attendance::{input, model, policy::AttendanceView};
use crate::{
    error::AppError,
    extract::access::Permitted,
    http::{Params, query_object},
    state::AppState,
};

const MISSING_MAX: usize = 50;
const WINDOW_MAX: usize = 120;

/// One register that a past working day expected and never got, or got part-marked.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct AttendancePostingLine {
    /// The day.
    pub date: String,
    /// The class.
    pub class_id: String,
    /// Its name.
    pub class_name: String,
    /// The section, if any.
    pub section_id: Option<String>,
    /// Its name.
    pub section_name: Option<String>,
}

/// How the last few school days were covered: what was expected, what was taken, what is missing.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct AttendancePosting {
    /// Today where the institution is.
    pub today: String,
    /// The oldest school day counted, or none when the window holds none.
    pub from: Option<String>,
    /// How many school days the window covers.
    pub days: usize,
    /// Registers expected.
    pub expected: usize,
    /// Registers taken, counted only against those still expected.
    pub posted: usize,
    /// The share taken, as a whole percentage.
    pub percent: Option<i64>,
    /// The missing registers, newest day first, capped at fifty.
    pub missing: Vec<AttendancePostingLine>,
    /// The real count of missing registers.
    pub missing_total: usize,
    /// Registers taken that left people unmarked, newest day first, capped at fifty.
    pub partial: Vec<AttendancePostingLine>,
    /// The real count of part-marked registers.
    pub partial_total: usize,
}

#[derive(FromRow)]
struct Group {
    class_id: String,
    section_id: Option<String>,
    class_name: String,
    section_name: Option<String>,
    students: i64,
}

type Key = (String, String, Option<String>);

/// How many school days back to count: the text read as JavaScript reads a number, cut to a whole
/// number from 1 to 31, and 7 when it is not a number.
fn window(raw: Option<&str>) -> usize {
    let wanted = raw.map_or(Some(7.0), |text| {
        let trimmed = text.trim_matches(domain_core::text::is_js_space);
        domain_core::text::js_number(trimmed)
    });
    match wanted {
        Some(n) if n.is_finite() => {
            #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // clamped to 1..=31
            let days = n.trunc().clamp(1.0, 31.0) as usize;
            days
        }
        _ => 7,
    }
}

/// The last `wanted` school days before today, newest first.
fn school_days(clock: &model::Clock, wanted: usize) -> Vec<String> {
    let mut dates: Vec<String> = Vec::new();
    let mut cursor = clock.today.clone();
    for _ in 0..(WINDOW_MAX * 4) {
        if dates.len() >= wanted {
            break;
        }
        let Some(previous) = add_days(&cursor, -1) else {
            break;
        };
        if clock.working_day(&previous) {
            dates.push(previous.clone());
        }
        cursor = previous;
    }
    dates
}

/// What the window's days hold: the groups with students, the registers taken, the marks per group.
async fn counted(
    conn: &mut sqlx::PgConnection,
    workspace: &str,
    dates: &[String],
) -> Result<(Vec<Group>, HashSet<Key>, HashMap<Key, i64>), AppError> {
    let groups: Vec<Group> = sqlx::query_as(
        "select s.class_id, s.section_id, c.name as class_name, sec.name as section_name, count(*) as students
           from student s
           join school_class c on c.id = s.class_id
           left join class_section sec on sec.id = s.section_id
          where s.workspace_id = $1 and s.class_id is not null
          group by s.class_id, s.section_id, c.name, c.position, sec.name
          order by c.position, c.name, sec.name",
    )
    .bind(workspace)
    .fetch_all(&mut *conn)
    .await?;
    let taken: Vec<(String, String, Option<String>)> = sqlx::query_as(
        "select date::text, class_id, section_id from attendance_register
          where workspace_id = $1 and date = any($2::text[]::date[])",
    )
    .bind(workspace)
    .bind(dates)
    .fetch_all(&mut *conn)
    .await?;
    let marked: Vec<(String, String, Option<String>, i64)> = sqlx::query_as(
        "select r.date::text, s.class_id, s.section_id, count(*)
           from attendance_record r join student s on s.id = r.student_id
          where r.workspace_id = $1 and r.date = any($2::text[]::date[]) and s.class_id is not null
          group by r.date, s.class_id, s.section_id",
    )
    .bind(workspace)
    .bind(dates)
    .fetch_all(conn)
    .await?;
    Ok((
        groups,
        taken.into_iter().collect(),
        marked
            .into_iter()
            .map(|(date, class, section, n)| ((date, class, section), n))
            .collect(),
    ))
}

/// Counts what each group owes on each day against the registers taken.
fn tally(
    posting: &mut AttendancePosting,
    dates: &[String],
    groups: &[Group],
    was_taken: &HashSet<Key>,
    marked_of: &HashMap<Key, i64>,
) {
    for day in dates {
        for group in groups {
            let key: Key = (
                day.clone(),
                group.class_id.clone(),
                group.section_id.clone(),
            );
            let line = || AttendancePostingLine {
                date: day.clone(),
                class_id: group.class_id.clone(),
                class_name: group.class_name.clone(),
                section_id: group.section_id.clone(),
                section_name: group.section_name.clone(),
            };
            if was_taken.contains(&key) {
                if marked_of.get(&key).copied().unwrap_or(0) < group.students {
                    posting.partial_total += 1;
                    if posting.partial.len() < MISSING_MAX {
                        posting.partial.push(line());
                    }
                }
                continue;
            }
            posting.missing_total += 1;
            if posting.missing.len() < MISSING_MAX {
                posting.missing.push(line());
            }
        }
    }
    posting.expected = groups.len() * dates.len();
    posting.posted = posting.expected - posting.missing_total;
    posting.percent = (posting.expected != 0).then(|| {
        let posted = i64::try_from(posting.posted).unwrap_or(0);
        let expected = i64::try_from(posting.expected).unwrap_or(1);
        (200 * posted + expected).div_euclid(2 * expected)
    });
}

/// How many registers the last school days expected and never got. A register is expected on every
/// school day that has at least one student in the group; today is left out, because its day is
/// not over.
#[utoipa::path(
    get,
    path = "/v1/attendance/posting",
    tag = "attendance",
    params(("days" = Option<String>, Query, description = "How many school days back, 1 to 31 (default 7)")),
    responses(
        (status = 200, body = AttendancePosting),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::attendance) async fn posting(
    State(state): State<AppState>,
    access: Permitted<AttendanceView>,
    params: Params,
) -> Result<Json<AttendancePosting>, AppError> {
    let query = input::posting_query(&query_object(&params))?;
    let ws = &access.workspace_id;
    let mut tx = TenantTx::begin(&state.pool, ws).await?;
    let conn = tx.conn();
    let clock = model::clock(conn, ws).await?;
    let dates = school_days(&clock, window(query.text("days")));
    let mut posting = AttendancePosting {
        today: clock.today.clone(),
        from: dates.last().cloned(),
        days: dates.len(),
        expected: 0,
        posted: 0,
        percent: None,
        missing: Vec::new(),
        missing_total: 0,
        partial: Vec::new(),
        partial_total: 0,
    };
    if dates.is_empty() {
        return Ok(Json(posting));
    }
    let (groups, was_taken, marked_of) = counted(conn, ws, &dates).await?;
    tally(&mut posting, &dates, &groups, &was_taken, &marked_of);
    Ok(Json(posting))
}

#[cfg(test)]
mod tests {
    use super::window;

    #[test]
    fn the_window_is_a_whole_number_of_days_from_one_to_thirty_one() {
        for (raw, want) in [
            (None, 7),
            (Some("5"), 5),
            (Some("0"), 1),
            (Some(""), 1),
            (Some("99"), 31),
            (Some("2.9"), 2),
            (Some("abc"), 7),
            (Some(" 4 "), 4),
            (Some("-3"), 1),
            (Some("Infinity"), 7),
        ] {
            assert_eq!(window(raw), want, "{raw:?}");
        }
    }
}
