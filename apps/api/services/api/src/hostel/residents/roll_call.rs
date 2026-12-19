//! The roll of tonight. Whoever is on duty marks each resident present or absent; a resident on an
//! approved leave needs no mark, and one nobody has marked stays "waiting" and is counted as not
//! accounted for. Nothing here infers a resident is safe from a missing record.

use api_contract::ApiError;
use axum::{Json, extract::State};
use domain_campus::hostel::{NightCounts, NightState, night_state, nights_counted};
use domain_core::names::full_name;
use persistence::tenant::TenantTx;
use serde::Serialize;
use sqlx::{FromRow, PgConnection};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::hostel::{
    input,
    policy::{HostelEdit, HostelView},
};
use crate::{
    error::AppError,
    extract::access::Permitted,
    http::{JsonBody, Params, query_object},
    shared::workspace_now,
    state::AppState,
};

/// One resident, and where tonight's roll stands for them.
#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct HostelNightRow {
    /// The resident.
    pub student_id: String,
    /// Their name.
    pub student_name: String,
    /// Their admission number, or empty.
    pub admission_number: String,
    /// Their class, or empty.
    pub class_name: String,
    /// Their building.
    pub building_name: String,
    /// Their room.
    pub room_label: String,
    /// Their bed.
    pub bed_label: String,
    /// `present`, `absent`, `on_leave` or `waiting`.
    pub state: &'static str,
    /// The note left with the mark, or empty.
    pub note: String,
}

/// The roll of one night: every current resident and where they stand.
#[derive(Debug, Serialize, ToSchema)]
pub struct HostelRollCall {
    /// The night, `YYYY-MM-DD`: a night belongs to the day it begins on.
    pub night: String,
    /// Every resident in a bed now.
    pub rows: Vec<HostelNightRow>,
    /// How the rows add up.
    pub counts: HostelNightCounts,
}

/// How a night's rows add up.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct HostelNightCounts {
    /// Recorded present.
    pub present: i64,
    /// Recorded absent.
    pub absent: i64,
    /// On an approved leave.
    pub on_leave: i64,
    /// Not yet accounted for.
    pub waiting: i64,
}

impl From<NightCounts> for HostelNightCounts {
    fn from(c: NightCounts) -> Self {
        Self {
            present: c.present,
            absent: c.absent,
            on_leave: c.on_leave,
            waiting: c.waiting,
        }
    }
}

#[derive(FromRow)]
struct Resident {
    student_id: String,
    first_name: String,
    last_name: String,
    admission_number: Option<String>,
    class_name: Option<String>,
    building_name: String,
    room_label: String,
    bed_label: String,
    mark: Option<String>,
    note: Option<String>,
    on_leave: bool,
}

/// Every resident in a bed now, with where the roll of `night` stands for them. `building` and
/// `student` narrow it.
async fn night(
    conn: &mut PgConnection,
    workspace: &str,
    night: &str,
    building: Option<&str>,
    student: Option<&str>,
) -> Result<Vec<(NightState, HostelNightRow)>, sqlx::Error> {
    let rows: Vec<Resident> = sqlx::query_as(
        "select s.id as student_id, s.first_name, s.last_name, s.admission_number, c.name as class_name,
                bu.name as building_name, r.label as room_label, b.label as bed_label,
                rc.status as mark, rc.note,
                exists (select 1 from hostel_leave l
                         where l.workspace_id = $1 and l.student_id = s.id and l.status = 'approved'
                           and l.leaves_on <= $2::date and l.returns_on > $2::date) as on_leave
           from hostel_allocation a
           join student s on s.id = a.student_id
           join hostel_bed b on b.id = a.bed_id
           join hostel_room r on r.id = b.room_id
           join hostel_building bu on bu.id = r.building_id
           left join school_class c on c.id = s.class_id
           left join hostel_roll_call rc on rc.student_id = a.student_id and rc.night = $2::date
          where a.workspace_id = $1 and a.ended_on is null
            and ($3::text is null or r.building_id = $3) and ($4::text is null or a.student_id = $4)
          order by bu.name, r.floor, length(r.label), r.label, length(b.label), b.label, a.id",
    )
    .bind(workspace)
    .bind(night)
    .bind(building)
    .bind(student)
    .fetch_all(conn)
    .await?;
    Ok(rows
        .into_iter()
        .map(|one| {
            let state = night_state(one.mark.as_deref(), one.on_leave);
            let row = HostelNightRow {
                state: state.as_str(),
                student_name: full_name(&one.first_name, Some(&one.last_name)),
                admission_number: one.admission_number.unwrap_or_default(),
                class_name: one.class_name.unwrap_or_default(),
                note: one.note.unwrap_or_default(),
                student_id: one.student_id,
                building_name: one.building_name,
                room_label: one.room_label,
                bed_label: one.bed_label,
            };
            (state, row)
        })
        .collect())
}

/// Tonight's roll: who is present, absent, on leave or not yet recorded.
#[utoipa::path(
    get,
    path = "/v1/hostel/roll-call",
    tag = "hostel",
    params(("buildingId" = Option<String>, Query, description = "Only this building")),
    responses(
        (status = 200, body = HostelRollCall),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::hostel) async fn roll_call(
    State(state): State<AppState>,
    access: Permitted<HostelView>,
    params: Params,
) -> Result<Json<HostelRollCall>, AppError> {
    let query = input::roll_call_query(&query_object(&params))?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let tonight = workspace_now::today(conn, &access.workspace_id).await?;
    let rows = night(
        conn,
        &access.workspace_id,
        &tonight,
        query.text("buildingId"),
        None,
    )
    .await?;
    let counts = nights_counted(rows.iter().map(|(state, _)| *state));
    Ok(Json(HostelRollCall {
        night: tonight,
        rows: rows.into_iter().map(|(_, row)| row).collect(),
        counts: counts.into(),
    }))
}

fn not_living() -> AppError {
    ApiError::not_found("That person is not living in the hostel.").into()
}

/// Mark a resident present or absent tonight, and answer with how they now stand.
#[utoipa::path(
    post,
    path = "/v1/hostel/roll-call",
    tag = "hostel",
    request_body(content = Value, description = "studentId, status (present or absent); note?"),
    responses(
        (status = 200, body = HostelNightRow),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "They are on an approved leave tonight, so they cannot be marked absent", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::hostel) async fn mark(
    State(state): State<AppState>,
    access: Permitted<HostelEdit>,
    JsonBody(body): JsonBody,
) -> Result<Json<HostelNightRow>, AppError> {
    let kept = input::roll_mark_body(&body)?;
    let student = kept.text("studentId").unwrap_or_default();
    let status = kept.text("status").unwrap_or_default();
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let tonight = workspace_now::today(conn, &access.workspace_id).await?;
    let current = night(conn, &access.workspace_id, &tonight, None, Some(student))
        .await?
        .into_iter()
        .next()
        .ok_or_else(not_living)?;
    if status == "absent" && current.0 == NightState::OnLeave {
        return Err(ApiError::conflict(
            "on-leave",
            "They are on an approved leave tonight, so they cannot be marked absent.",
        )
        .into());
    }
    // Two people marking the same resident first, at once: the later mark wins instead of failing.
    sqlx::query(
        "insert into hostel_roll_call (id, workspace_id, student_id, night, status, note, recorded_by)
         values ($1, $2, $3, $4::date, $5, $6, $7)
         on conflict (student_id, night) do update
            set status = excluded.status, note = excluded.note, recorded_by = excluded.recorded_by",
    )
    .bind(Uuid::new_v4().to_string())
    .bind(&access.workspace_id)
    .bind(student)
    .bind(&tonight)
    .bind(status)
    .bind(kept.text("note").unwrap_or_default())
    .bind(&access.member_id)
    .execute(&mut *conn)
    .await?;
    let row = night(conn, &access.workspace_id, &tonight, None, Some(student))
        .await?
        .into_iter()
        .next()
        .ok_or_else(not_living)?;
    tx.commit().await?;
    Ok(Json(row.1))
}
