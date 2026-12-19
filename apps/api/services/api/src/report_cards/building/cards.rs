//! Report cards: a group's cards worked out together, and one student's card.

use api_contract::ApiError;
use axum::{
    Json,
    extract::{Path, State},
};
use domain_academic::exams::{ChildExamResult, entry_of};
use domain_core::names::full_name;
use persistence::tenant::TenantTx;
use serde::Serialize;
use sqlx::{FromRow, PgConnection};
use utoipa::ToSchema;

use crate::report_cards::{
    building::assemble::{KeptRow, Parts, Place, build, counts_of, guardians_of, kept_for},
    building::card_types::ReportCard,
    input,
    model::{self, Scope},
    policy::ReportCardsView,
};
use crate::{
    error::AppError,
    exams::{Only, published_results_of, published_sheets},
    extract::access::Permitted,
    http::{Params, record_id},
    questions::letterhead_of,
    state::AppState,
};

/// Every student's report card in a group.
#[derive(Debug, Serialize, ToSchema)]
pub struct ReportCardList {
    /// The cards, by student name.
    pub cards: Vec<ReportCard>,
}

/// Every student's report card in a group, worked out together so each exam's results are read once.
pub(in crate::report_cards) async fn class_cards(
    conn: &mut PgConnection,
    workspace_id: &str,
    class_id: Option<&str>,
    year_id: Option<&str>,
    term_id: Option<&str>,
) -> Result<Vec<ReportCard>, AppError> {
    let group = model::group_of(conn, workspace_id, class_id, false).await?;
    let Scope { year, term } = model::scope(conn, workspace_id, year_id, term_id).await?;
    let roster = model::roster(conn, workspace_id, &group.id, &year).await?;
    let ids: Vec<String> = roster.iter().map(|w| w.id.clone()).collect();
    let range = model::period(conn, workspace_id, &year, term.as_ref()).await?;

    let institution = letterhead_of(conn, workspace_id).await?;
    let only = Only {
        year_id: Some(&year.id),
        from: term.as_ref().map(|t| t.start_date.as_str()),
        to: term.as_ref().map(|t| t.end_date.as_str()),
    };
    let sheets = published_sheets(conn, workspace_id, &group.id, only).await?;
    let remarks = model::remarks_of(conn, &year.id, term.as_ref().map(|t| t.id.as_str())).await?;
    let kept = kept_for(conn, &year.id, &ids).await?;
    let leads = guardians_of(conn, &ids).await?;
    let counts = counts_of(conn, workspace_id, &ids, &range).await?;
    let shared = model::release_of(
        conn,
        &group.id,
        &year.id,
        term.as_ref().map(|t| t.id.as_str()),
    )
    .await?
    .is_some();

    Ok(roster
        .into_iter()
        .map(|who| {
            let entries: Vec<ChildExamResult> = sheets
                .iter()
                .filter_map(|(brief, sheet)| entry_of(brief, sheet, &who.id))
                .collect();
            let row = kept.iter().find(|k| k.student_id == who.id);
            build(Parts {
                institution: institution.clone(),
                year: year.clone(),
                term: term.clone(),
                place: Place {
                    class_id: Some(group.id.clone()),
                    class_name: row.map_or_else(|| group.name.clone(), |r| r.class_name.clone()),
                    section_name: row.map_or_else(
                        || who.section_name.clone().unwrap_or_default(),
                        |r| r.section_name.clone(),
                    ),
                },
                guardian: leads.get(&who.id).cloned(),
                entries,
                remark: remarks
                    .iter()
                    .find(|(id, _)| *id == who.id)
                    .map(|(_, r)| r.clone()),
                kept: row.map(KeptRow::outcome),
                counts: counts.get(&who.id).copied(),
                range: range.clone(),
                released: shared,
                who,
            })
        })
        .collect())
}

#[derive(FromRow)]
struct StudentRow {
    first_name: String,
    last_name: Option<String>,
    admission_number: Option<String>,
    date_of_birth: Option<String>,
    class_id: Option<String>,
    class_name: Option<String>,
    section_name: Option<String>,
}

/// One student's report card, as the school sees it: remarks and all, whether or not it has been shared.
pub(crate) async fn card_of(
    conn: &mut PgConnection,
    workspace_id: &str,
    student_id: &str,
    year_id: Option<&str>,
    term_id: Option<&str>,
) -> Result<ReportCard, AppError> {
    let row: StudentRow = sqlx::query_as(
        "select s.first_name, s.last_name, s.admission_number, s.date_of_birth::text as date_of_birth,
                s.class_id, c.name as class_name, cs.name as section_name
           from student s
           left join school_class c on c.id = s.class_id
           left join class_section cs on cs.id = s.section_id
          where s.id = $1 and s.workspace_id = $2",
    )
    .bind(student_id)
    .bind(workspace_id)
    .fetch_optional(&mut *conn)
    .await?
    .ok_or_else(|| ApiError::not_found("That {person} was not found."))?;
    let Scope { year, term } = model::scope(conn, workspace_id, year_id, term_id).await?;
    let range = model::period(conn, workspace_id, &year, term.as_ref()).await?;
    let term_key = term.as_ref().map(|t| t.id.as_str());

    let only = Only {
        year_id: Some(&year.id),
        from: term.as_ref().map(|t| t.start_date.as_str()),
        to: term.as_ref().map(|t| t.end_date.as_str()),
    };
    let entries = published_results_of(conn, workspace_id, student_id, only).await?;
    let ids = [student_id.to_owned()];
    let guardian = guardians_of(conn, &ids).await?.remove(student_id);
    let kept = kept_for(conn, &year.id, &ids).await?.into_iter().next();
    let remark = model::remarks_of(conn, &year.id, term_key)
        .await?
        .into_iter()
        .find(|(id, _)| id == student_id)
        .map(|(_, r)| r);
    let institution = letterhead_of(conn, workspace_id).await?;
    let counts = counts_of(conn, workspace_id, &ids, &range)
        .await?
        .remove(student_id);

    // Where they were that year: what was written down when it ended, or where they are now.
    let class_id = kept
        .as_ref()
        .and_then(|k| k.class_id.clone())
        .or(row.class_id);
    let shared = match &class_id {
        Some(class) => model::release_of(conn, class, &year.id, term_key)
            .await?
            .is_some(),
        None => false,
    };
    Ok(build(Parts {
        institution,
        year,
        term,
        who: model::Rostered {
            id: student_id.to_owned(),
            name: full_name(&row.first_name, row.last_name.as_deref()),
            admission_number: row.admission_number,
            date_of_birth: row.date_of_birth,
            section_name: None,
        },
        place: Place {
            class_id,
            class_name: kept
                .as_ref()
                .map(|k| k.class_name.clone())
                .or(row.class_name)
                .unwrap_or_default(),
            section_name: kept
                .as_ref()
                .map(|k| k.section_name.clone())
                .or(row.section_name)
                .unwrap_or_default(),
        },
        guardian,
        entries,
        remark,
        counts,
        range,
        released: shared,
        kept: kept.as_ref().map(KeptRow::outcome),
    }))
}

/// Every student's report card in a group, for printing together.
#[utoipa::path(
    get,
    path = "/v1/report-cards/cards",
    tag = "report-cards",
    params(
        ("classId" = String, Query, description = "The group"),
        ("yearId" = Option<String>, Query, description = "The year; the running one by default"),
        ("termId" = Option<String>, Query, description = "A term of that year; the whole year by default"),
    ),
    responses(
        (status = 200, body = ReportCardList),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::report_cards) async fn cards(
    State(state): State<AppState>,
    access: Permitted<ReportCardsView>,
    params: Params,
) -> Result<Json<ReportCardList>, AppError> {
    let query = input::class_scope_query(&params)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let cards = class_cards(
        tx.conn(),
        &access.workspace_id,
        query.text("classId"),
        query.text("yearId"),
        query.text("termId"),
    )
    .await?;
    Ok(Json(ReportCardList { cards }))
}

/// One student's report card, as the school sees it.
#[utoipa::path(
    get,
    path = "/v1/report-cards/students/{id}",
    tag = "report-cards",
    params(
        ("id" = String, Path, description = "The student"),
        ("yearId" = Option<String>, Query, description = "The year; the running one by default"),
        ("termId" = Option<String>, Query, description = "A term of that year; the whole year by default"),
    ),
    responses(
        (status = 200, body = ReportCard),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::report_cards) async fn card(
    State(state): State<AppState>,
    access: Permitted<ReportCardsView>,
    Path(id): Path<String>,
    params: Params,
) -> Result<Json<ReportCard>, AppError> {
    record_id(&id)?;
    let query = input::scope_query(&params)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let card = card_of(
        tx.conn(),
        &access.workspace_id,
        &id,
        query.text("yearId"),
        query.text("termId"),
    )
    .await?;
    Ok(Json(card))
}
