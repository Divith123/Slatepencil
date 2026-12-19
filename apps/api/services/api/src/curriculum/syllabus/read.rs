//! Reading a syllabus: its year, its plan and where each section stands.

use std::collections::HashSet;

use api_contract::ApiError;
use domain_academic::curriculum::{Progress, progress_of, sum_progress};
use sqlx::PgConnection;

use crate::curriculum::model::{
    ISO, Read, Syllabus, SyllabusCan, SyllabusCoverage, SyllabusDetail, SyllabusDraft,
    SyllabusNamed, SyllabusProgress, SyllabusSectionProgress, SyllabusTopic, SyllabusVersion, Year,
    find, may_mark, may_plan, oversees, topics_of,
};
use crate::{
    error::AppError,
    extract::access::Access,
    shared::workspace_now,
    timetable::staffing::teaching::{SectionTeaching, teaching_of},
};

/// The year asked for, or the current one, or the latest one when none is current.
pub(in crate::curriculum) async fn year_of(
    conn: &mut PgConnection,
    workspace: &str,
    year_id: Option<&str>,
) -> Result<Option<Year>, AppError> {
    let year: Option<Year> = sqlx::query_as(
        "select id, name, start_date::text as start_date, end_date::text as end_date,
                (closed_at is not null and reopened_at is null) as locked
           from academic_year
          where workspace_id = $1 and ($2::text is null or id = $2)
          order by (status = 'current') desc, start_date desc, id limit 1",
    )
    .bind(workspace)
    .bind(year_id)
    .fetch_optional(conn)
    .await?;
    if year_id.is_some() && year.is_none() {
        return Err(ApiError::not_found("That {academicYear} was not found.").into());
    }
    Ok(year)
}

/// The syllabus as the list shows it.
pub(in crate::curriculum) fn present(
    read: &Read,
    progress: Progress,
    sections: usize,
    has_draft: bool,
) -> Syllabus {
    Syllabus {
        id: read.id.clone(),
        year: read.year().reference(),
        class: SyllabusNamed {
            id: read.class_id.clone(),
            name: read.class_name.clone(),
        },
        subject: SyllabusNamed {
            id: read.subject_id.clone(),
            name: read.subject_name.clone(),
        },
        published: read.published_version,
        has_draft,
        progress: SyllabusProgress::from(progress),
        section_count: sections,
        updated_at: read.updated_at.clone(),
    }
}

fn pairs(topics: &[crate::curriculum::model::SyllabusTopic]) -> Vec<(&str, Option<&str>)> {
    topics
        .iter()
        .map(|t| (t.lineage.as_str(), t.planned_by.as_deref()))
        .collect()
}

/// A syllabus's versions (newest first, with their topic counts) and every mark of coverage.
async fn history(
    conn: &mut PgConnection,
    id: &str,
) -> Result<
    (
        Vec<SyllabusVersion>,
        Vec<(Option<String>, SyllabusCoverage)>,
    ),
    AppError,
> {
    let versions: Vec<SyllabusVersion> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select v.id, v.version, v.status, v.note, count(t.id) as topic_count, v.created_by_name,
                to_char(v.published_at, {ISO}) as published_at, v.published_by_name
           from syllabus_version v left join syllabus_topic t on t.version_id = v.id
          where v.syllabus_id = $1
          group by v.id order by v.version desc"
    )))
    .bind(id)
    .fetch_all(&mut *conn)
    .await?;
    let coverage = sqlx::query_as::<_, (Option<String>, String, String, String, String)>(
        "select section_id, lineage, covered_on::text, marked_by_name, note from syllabus_coverage
          where syllabus_id = $1 order by covered_on, lineage",
    )
    .bind(id)
    .fetch_all(conn)
    .await?
    .into_iter()
    .map(|(section, lineage, covered_on, marked_by_name, note)| {
        (
            section,
            SyllabusCoverage {
                lineage,
                covered_on,
                marked_by_name,
                note,
            },
        )
    })
    .collect();
    Ok((versions, coverage))
}

/// Where each section stands against the plan in force.
fn section_progress(
    access: &Access,
    teaching: &[SectionTeaching],
    coverage: &[(Option<String>, SyllabusCoverage)],
    (topics, markable): (&[SyllabusTopic], bool),
    today: &str,
) -> Vec<SyllabusSectionProgress> {
    teaching
        .iter()
        .map(|section| {
            let marks: Vec<&SyllabusCoverage> = coverage
                .iter()
                .filter(|(s, _)| *s == section.section_id)
                .map(|(_, c)| c)
                .collect();
            let covered: HashSet<&str> = marks.iter().map(|m| m.lineage.as_str()).collect();
            SyllabusSectionProgress {
                section_id: section.section_id.clone(),
                name: section.name.clone(),
                teachers: section
                    .teachers
                    .iter()
                    .map(|(_, name)| name.clone())
                    .collect(),
                progress: SyllabusProgress::from(progress_of(&pairs(topics), &covered, today)),
                covered: marks.into_iter().cloned().collect(),
                can_mark: markable && may_mark(access, section),
            }
        })
        .collect()
}

/// One syllabus: the plan in force, its versions and each section's progress.
pub(in crate::curriculum) async fn detail(
    conn: &mut PgConnection,
    access: &Access,
    id: &str,
) -> Result<SyllabusDetail, AppError> {
    let ws = &access.workspace_id;
    let read = find(conn, ws, id).await?;
    let teaching = teaching_of(conn, ws, &read.class_id, &read.subject_id).await?;
    let (versions, coverage) = history(conn, id).await?;
    let today = workspace_now::today(conn, ws).await?;
    let published = versions.iter().find(|v| v.status == "published");
    let draft = versions.iter().find(|v| v.status == "draft");
    let plans = may_plan(access, &teaching);
    let topics = match published {
        Some(version) => topics_of(conn, &version.id).await?,
        None => Vec::new(),
    };
    let draft_topics = match draft {
        Some(version) if plans => Some(topics_of(conn, &version.id).await?),
        _ => None,
    };
    let year = read.year();
    let sections = section_progress(
        access,
        &teaching,
        &coverage,
        (&topics, published.is_some() && !year.locked),
        &today,
    );
    let total = sum_progress(
        &sections
            .iter()
            .map(|s| Progress {
                total: s.progress.total,
                covered: s.progress.covered,
                behind: s.progress.behind,
                due: s.progress.due,
            })
            .collect::<Vec<_>>(),
    );
    Ok(SyllabusDetail {
        syllabus: present(&read, total, sections.len(), draft.is_some()),
        topics,
        draft: draft
            .zip(draft_topics)
            .map(|(version, topics)| SyllabusDraft {
                note: version.note.clone(),
                topics,
            }),
        versions,
        sections,
        today,
        can: SyllabusCan {
            plan: plans && !year.locked,
            remove: oversees(access) && !year.locked,
        },
    })
}
