//! Who sleeps where: the stays, and the students who could be given a bed.

use axum::{Json, extract::State};
use domain_core::names::full_name;
use persistence::tenant::TenantTx;
use serde::Serialize;
use sqlx::{FromRow, PgConnection};
use utoipa::ToSchema;

use crate::hostel::{input, policy::HostelView};
use crate::{
    error::AppError,
    extract::access::Permitted,
    http::{Page, PageBounds, Params, like_pattern, query_object, search_text},
    state::AppState,
};

/// One stay: a resident in a bed from one day until they left, or still.
#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct HostelStay {
    /// The stay.
    pub id: String,
    /// The resident.
    pub student_id: String,
    /// Their name.
    pub student_name: String,
    /// Their admission number, or empty.
    pub admission_number: String,
    /// Their class, or empty.
    pub class_name: String,
    /// The bed.
    pub bed_id: String,
    /// Its label.
    pub bed_label: String,
    /// The room.
    pub room_id: String,
    /// Its label.
    pub room_label: String,
    /// The building.
    pub building_id: String,
    /// Its name.
    pub building_name: String,
    /// The day the stay began, `YYYY-MM-DD`.
    pub started_on: String,
    /// The day it ended, if it has.
    pub ended_on: Option<String>,
}

#[derive(FromRow)]
pub(in crate::hostel) struct StayRow {
    id: String,
    student_id: String,
    first_name: String,
    last_name: String,
    admission_number: Option<String>,
    class_name: Option<String>,
    bed_id: String,
    bed_label: String,
    room_id: String,
    room_label: String,
    building_id: String,
    building_name: String,
    started_on: String,
    ended_on: Option<String>,
}

impl StayRow {
    pub(in crate::hostel) fn into_stay(self) -> HostelStay {
        HostelStay {
            student_name: full_name(&self.first_name, Some(&self.last_name)),
            admission_number: self.admission_number.unwrap_or_default(),
            class_name: self.class_name.unwrap_or_default(),
            id: self.id,
            student_id: self.student_id,
            bed_id: self.bed_id,
            bed_label: self.bed_label,
            room_id: self.room_id,
            room_label: self.room_label,
            building_id: self.building_id,
            building_name: self.building_name,
            started_on: self.started_on,
            ended_on: self.ended_on,
        }
    }
}

/// The stay select; `where` and `order by` are appended.
pub(in crate::hostel) const STAY_SELECT: &str = "select a.id, s.id as student_id, s.first_name, s.last_name, s.admission_number,
        c.name as class_name, b.id as bed_id, b.label as bed_label, r.id as room_id, r.label as room_label,
        bu.id as building_id, bu.name as building_name, a.started_on::text as started_on, a.ended_on::text as ended_on
   from hostel_allocation a
   join student s on s.id = a.student_id
   join hostel_bed b on b.id = a.bed_id
   join hostel_room r on r.id = b.room_id
   join hostel_building bu on bu.id = r.building_id
   left join school_class c on c.id = s.class_id";

/// One stay of this institution.
pub(in crate::hostel) async fn stay(
    conn: &mut PgConnection,
    workspace: &str,
    id: &str,
) -> Result<HostelStay, AppError> {
    let row: Option<StayRow> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "{STAY_SELECT} where a.workspace_id = $1 and a.id = $2"
    )))
    .bind(workspace)
    .bind(id)
    .fetch_optional(conn)
    .await?;
    row.map(StayRow::into_stay).ok_or_else(|| {
        tracing::error!(%id, "a hostel stay could not be read back");
        api_contract::ApiError::Internal.into()
    })
}

/// A page of stays.
#[derive(Debug, Serialize, ToSchema)]
pub struct HostelStayList {
    /// The stays on this page: by building, floor, room and bed.
    pub stays: Vec<HostelStay>,
    /// How many match in all.
    pub total: i64,
}

/// A student who could be given a bed: enough to choose the right person, and nothing more.
#[derive(Debug, Serialize, ToSchema, FromRow)]
pub struct HostelCandidate {
    /// The student.
    pub id: String,
    /// Their name.
    pub name: String,
    /// Admission number and class, `A-12 · Class 5`.
    pub detail: String,
}

/// Who sleeps where, now or over time.
#[utoipa::path(
    get,
    path = "/v1/hostel/allocations",
    tag = "hostel",
    params(
        ("buildingId" = Option<String>, Query, description = "Only this building"),
        ("studentId" = Option<String>, Query, description = "Only this resident"),
        ("q" = Option<String>, Query, description = "A name or admission number, or part of one"),
        ("show" = Option<String>, Query, description = "`current` (the default) or `all` to add the stays that have ended"),
        ("limit" = Option<i64>, Query, description = "1 to 200, default 100"),
        ("offset" = Option<i64>, Query, description = "Rows to skip"),
    ),
    responses(
        (status = 200, body = HostelStayList),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::hostel) async fn list(
    State(state): State<AppState>,
    access: Permitted<HostelView>,
    params: Params,
) -> Result<Json<HostelStayList>, AppError> {
    let query = input::stays_query(&query_object(&params))?;
    let page = Page::read(
        params.get("limit"),
        params.get("offset"),
        PageBounds::default(),
    );
    let text = search_text(query.text("q"));
    let pattern = (!text.is_empty()).then(|| like_pattern(&text));
    let filter = "a.workspace_id = $1 and ($2 or a.ended_on is null)
        and ($3::text is null or r.building_id = $3) and ($4::text is null or a.student_id = $4)
        and ($5::text is null or lower(concat_ws(' ', s.first_name, s.last_name)) like $5
             or lower(coalesce(s.admission_number, '')) like $5)";
    let all = query.text("show") == Some("all");
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let rows: Vec<StayRow> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "{STAY_SELECT} where {filter}
          order by bu.name, r.floor, length(r.label), r.label, length(b.label), b.label, a.started_on, a.id
          limit $6 offset $7"
    )))
    .bind(&access.workspace_id)
    .bind(all)
    .bind(query.text("buildingId"))
    .bind(query.text("studentId"))
    .bind(&pattern)
    .bind(page.limit)
    .bind(page.offset)
    .fetch_all(&mut *conn)
    .await?;
    let total = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
        "select count(*) from hostel_allocation a
           join student s on s.id = a.student_id
           join hostel_bed b on b.id = a.bed_id
           join hostel_room r on r.id = b.room_id
          where {filter}"
    )))
    .bind(&access.workspace_id)
    .bind(all)
    .bind(query.text("buildingId"))
    .bind(query.text("studentId"))
    .bind(&pattern)
    .fetch_one(conn)
    .await?;
    Ok(Json(HostelStayList {
        stays: rows.into_iter().map(StayRow::into_stay).collect(),
        total,
    }))
}

#[derive(FromRow)]
struct CandidateRow {
    id: String,
    first_name: String,
    last_name: String,
    admission_number: Option<String>,
    class_name: Option<String>,
}

/// A list of students who could be given a bed.
#[derive(Debug, Serialize, ToSchema)]
pub struct HostelCandidateList {
    /// At most 50 current students with no bed, by name.
    pub candidates: Vec<HostelCandidate>,
}

/// Students who could be given a bed, found by name or number: current students with no bed. The
/// desk needs only enough to choose the right person, so this returns no contact details and does
/// not depend on the right to open the student register.
#[utoipa::path(
    get,
    path = "/v1/hostel/candidates",
    tag = "hostel",
    params(("q" = Option<String>, Query, description = "A name or admission number, or part of one")),
    responses(
        (status = 200, body = HostelCandidateList),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::hostel) async fn candidates(
    State(state): State<AppState>,
    access: Permitted<HostelView>,
    params: Params,
) -> Result<Json<HostelCandidateList>, AppError> {
    let query = input::candidates_query(&query_object(&params))?;
    let pattern = like_pattern(&search_text(query.text("q")));
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let rows: Vec<CandidateRow> = sqlx::query_as(
        "select s.id, s.first_name, s.last_name, s.admission_number, c.name as class_name
           from student s left join school_class c on c.id = s.class_id
          where s.workspace_id = $1 and s.status = 'active'
            and not exists (select 1 from hostel_allocation a where a.student_id = s.id and a.ended_on is null)
            and (lower(concat_ws(' ', s.first_name, s.last_name)) like $2
                 or lower(coalesce(s.admission_number, '')) like $2)
          order by s.first_name, s.last_name, s.id
          limit 50",
    )
    .bind(&access.workspace_id)
    .bind(&pattern)
    .fetch_all(tx.conn())
    .await?;
    let candidates = rows
        .into_iter()
        .map(|one| HostelCandidate {
            detail: [one.admission_number, one.class_name]
                .into_iter()
                .flatten()
                .filter(|part| !part.is_empty())
                .collect::<Vec<_>>()
                .join(" · "),
            name: full_name(&one.first_name, Some(&one.last_name)),
            id: one.id,
        })
        .collect();
    Ok(Json(HostelCandidateList { candidates }))
}
