//! Carrying a resolved plan out: the year switches, each student's year is written down, the students
//! move, and each student's timeline says what became of them. All of it runs in the transaction the
//! commit opened.

use std::collections::HashMap;

use domain_academic::rollover::{ClassInfo, Counts, Outcome, Resolved, Sitter, place_label};
use domain_core::text::escape_braces;
use sqlx::PgConnection;
use uuid::Uuid;

use super::load::YearRow;
use crate::extract::access::Access;

/// Where students go: a class and section (or none) and whether they stay on the register.
struct Group {
    class_id: Option<String>,
    section_id: Option<String>,
    status: &'static str,
    ids: Vec<String>,
    all_stay: bool,
}

/// One student's year as it is written down: the columns of `student_year`, one list each.
#[derive(Default)]
struct History {
    students: Vec<String>,
    class_ids: Vec<String>,
    class_names: Vec<String>,
    section_ids: Vec<Option<String>>,
    section_names: Vec<String>,
    outcomes: Vec<String>,
    moved_to: Vec<String>,
}

/// The rows a plan writes, built before anything is written.
#[derive(Default)]
struct Rows {
    history: History,
    groups: Vec<Group>,
    summaries: Vec<String>,
}

/// The names of the places students are in and go to.
struct Places<'a> {
    named: HashMap<&'a str, &'a ClassInfo>,
}

impl<'a> Places<'a> {
    fn new(classes: &'a [ClassInfo]) -> Self {
        Self {
            named: classes.iter().map(|c| (c.id.as_str(), c)).collect(),
        }
    }

    fn section_name(&self, class_id: &str, section_id: Option<&str>) -> &str {
        self.named
            .get(class_id)
            .and_then(|class| {
                class
                    .sections
                    .iter()
                    .find(|s| Some(s.id.as_str()) == section_id)
            })
            .map_or("", |section| section.name.as_str())
    }

    fn label(&self, class_id: &str, section_id: Option<&str>) -> String {
        self.named.get(class_id).map_or_else(String::new, |class| {
            place_label(&class.name, self.section_name(class_id, section_id))
        })
    }
}

/// Where a student is on the register after the plan: a class and section, and whether they stay.
fn after(sitter: &Sitter, outcome: &Outcome) -> (Option<String>, Option<String>, &'static str) {
    match outcome {
        Outcome::Promoted {
            class_id,
            section_id,
        } => (Some(class_id.clone()), section_id.clone(), "active"),
        Outcome::Repeated => (
            Some(sitter.class_id.clone()),
            sitter.section_id.clone(),
            "active",
        ),
        _ => (None, None, "former"),
    }
}

/// What a student's timeline says of the plan.
fn summary(outcome: &Outcome, before: &str, moved_to: &str, years: (&str, &str)) -> String {
    let (ending, starting) = years;
    let (before, moved_to) = (escape_braces(before), escape_braces(moved_to));
    match outcome {
        Outcome::Promoted { .. } => format!(
            "moved up from {before} to {moved_to} for {}",
            escape_braces(starting)
        ),
        Outcome::Repeated => format!("stays in {before} for {}", escape_braces(starting)),
        Outcome::Graduated => format!(
            "graduated from {before} at the end of {}",
            escape_braces(ending)
        ),
        Outcome::Left => format!("left {before} at the end of {}", escape_braces(ending)),
    }
}

fn rows_of(classes: &[ClassInfo], resolved: &Resolved, years: (&str, &str)) -> (Rows, Counts) {
    let places = Places::new(classes);
    let mut rows = Rows::default();
    let mut counts = Counts::default();
    let mut index: HashMap<String, usize> = HashMap::new();
    for (sitter, outcome) in &resolved.results {
        counts.add(outcome);
        let section = sitter.section_id.as_deref();
        let before = places.label(&sitter.class_id, section);
        let moved_to = match outcome {
            Outcome::Promoted {
                class_id,
                section_id,
            } => places.label(class_id, section_id.as_deref()),
            Outcome::Repeated => before.clone(),
            _ => String::new(),
        };
        let history = &mut rows.history;
        history.students.push(sitter.id.clone());
        history.class_ids.push(sitter.class_id.clone());
        history.class_names.push(
            places
                .named
                .get(sitter.class_id.as_str())
                .map_or_else(String::new, |c| c.name.clone()),
        );
        history.section_ids.push(sitter.section_id.clone());
        history
            .section_names
            .push(places.section_name(&sitter.class_id, section).to_owned());
        history.outcomes.push(outcome.name().to_owned());
        history.moved_to.push(moved_to.clone());

        let (class_id, section_id, status) = after(sitter, outcome);
        let key = format!(
            "{}:{}:{status}",
            class_id.as_deref().unwrap_or_default(),
            section_id.as_deref().unwrap_or_default()
        );
        let at = *index.entry(key).or_insert_with(|| {
            rows.groups.push(Group {
                class_id,
                section_id,
                status,
                ids: Vec::new(),
                all_stay: true,
            });
            rows.groups.len() - 1
        });
        if let Some(group) = rows.groups.get_mut(at) {
            group.ids.push(sitter.id.clone());
            group.all_stay &= matches!(outcome, Outcome::Repeated);
        }
        rows.summaries
            .push(summary(outcome, &before, &moved_to, years));
    }
    (rows, counts)
}

/// Makes `target` the running year and the running one completed, writing down who sat the ending
/// year's exams first so what follows (moving students up) cannot change it.
async fn switch_to(
    conn: &mut PgConnection,
    workspace_id: &str,
    target_id: &str,
) -> Result<(), sqlx::Error> {
    let ended: Vec<String> = sqlx::query_scalar(
        "update academic_year set status = 'completed', closed_at = now() at time zone 'utc',
                updated_at = now() at time zone 'utc'
          where workspace_id = $1 and status = 'current' and id <> $2 returning id",
    )
    .bind(workspace_id)
    .bind(target_id)
    .fetch_all(&mut *conn)
    .await?;
    for old in &ended {
        crate::academic::freeze_exams(conn, old).await?;
    }
    sqlx::query(
        "update academic_year set status = 'current', closed_at = null, reopened_at = null,
                updated_at = now() at time zone 'utc' where id = $1",
    )
    .bind(target_id)
    .execute(conn)
    .await?;
    Ok(())
}

async fn write_history(
    conn: &mut PgConnection,
    workspace_id: &str,
    year_id: &str,
    history: &History,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "insert into student_year (id, workspace_id, academic_year_id, student_id, class_id, class_name,
                section_id, section_name, outcome, moved_to, created_at, updated_at)
         select gen_random_uuid()::text, $1, $2, h.student_id, h.class_id, h.class_name, h.section_id,
                h.section_name, h.outcome, h.moved_to, now() at time zone 'utc', now() at time zone 'utc'
           from unnest($3::text[], $4::text[], $5::text[], $6::text[], $7::text[], $8::text[], $9::text[])
                as h(student_id, class_id, class_name, section_id, section_name, outcome, moved_to)",
    )
    .bind(workspace_id)
    .bind(year_id)
    .bind(&history.students)
    .bind(&history.class_ids)
    .bind(&history.class_names)
    .bind(&history.section_ids)
    .bind(&history.section_names)
    .bind(&history.outcomes)
    .bind(&history.moved_to)
    .execute(conn)
    .await?;
    Ok(())
}

async fn move_students(
    conn: &mut PgConnection,
    workspace_id: &str,
    groups: &[Group],
) -> Result<(), sqlx::Error> {
    for group in groups {
        // Those who stay are not touched, so their record does not say it changed.
        if group.status == "active" && group.all_stay {
            continue;
        }
        sqlx::query(
            "update student set class_id = $3, section_id = $4, status = $5, updated_at = now() at time zone 'utc'
              where workspace_id = $1 and id = any($2)",
        )
        .bind(workspace_id)
        .bind(&group.ids)
        .bind(&group.class_id)
        .bind(&group.section_id)
        .bind(group.status)
        .execute(&mut *conn)
        .await?;
    }
    Ok(())
}

async fn write_timeline(
    conn: &mut PgConnection,
    access: &Access,
    rows: &Rows,
    years: (&str, &str),
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "insert into record_activity (id, workspace_id, target_type, target_id, kind, summary, details, actor_id, actor_name)
         select gen_random_uuid()::text, $1, 'student', t.student_id, 'student.moved_up', t.summary,
                jsonb_build_object('from', $2::text, 'to', $3::text, 'outcome', t.outcome), $4, $5
           from unnest($6::text[], $7::text[], $8::text[]) as t(student_id, summary, outcome)",
    )
    .bind(&access.workspace_id)
    .bind(years.0)
    .bind(years.1)
    .bind(&access.member_id)
    .bind(&access.user.name)
    .bind(&rows.history.students)
    .bind(&rows.summaries)
    .bind(&rows.history.outcomes)
    .execute(conn)
    .await?;
    Ok(())
}

async fn record_event(
    conn: &mut PgConnection,
    access: &Access,
    year: &YearRow,
    reason: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "insert into academic_year_event (id, academic_year_id, workspace_id, action, reason, actor_id, actor_name, created_at)
         values ($1, $2, $3, 'made_current', $4, $5, $6, now() at time zone 'utc')",
    )
    .bind(Uuid::new_v4().to_string())
    .bind(&year.id)
    .bind(&access.workspace_id)
    .bind(reason)
    .bind(&access.user.id)
    .bind(&access.user.name)
    .execute(conn)
    .await?;
    Ok(())
}

/// Ends `ending`, starts `starting` and moves the students as the plan says. Returns what became of
/// them.
pub(super) async fn carry_out(
    conn: &mut PgConnection,
    access: &Access,
    classes: &[ClassInfo],
    resolved: &Resolved,
    years: (&YearRow, &YearRow),
) -> Result<Counts, sqlx::Error> {
    let (ending, starting) = years;
    let workspace = access.workspace_id.as_str();
    switch_to(conn, workspace, &starting.id).await?;
    let names = (ending.name.as_str(), starting.name.as_str());
    let (rows, counts) = rows_of(classes, resolved, names);
    write_history(conn, workspace, &ending.id, &rows.history).await?;
    move_students(conn, workspace, &rows.groups).await?;
    write_timeline(conn, access, &rows, names).await?;
    record_event(
        conn,
        access,
        starting,
        &format!(
            "Closed {}; {} moved up, {} stayed, {} left",
            ending.name,
            counts.promoted,
            counts.repeated,
            counts.graduated + counts.left
        ),
    )
    .await?;
    Ok(counts)
}
