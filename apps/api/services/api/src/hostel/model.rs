//! The hostel as built: buildings, the rooms in them and the beds in those, with whoever is in each
//! bed.

use std::collections::HashMap;

use api_contract::ApiError;
use domain_core::names::{compare_names, full_name};
use serde::Serialize;
use sqlx::{FromRow, PgConnection};
use utoipa::ToSchema;

use crate::error::AppError;

/// `YYYY-MM-DD"T"HH24:MI:SS.MS"Z"`, how the legacy printed a timestamp (`toISOString`).
pub(super) const ISO: &str = r#"'YYYY-MM-DD"T"HH24:MI:SS.MS"Z"'"#;

/// One resident in a bed, as the bed shows them.
#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct HostelOccupant {
    /// The stay.
    pub allocation_id: String,
    /// The resident.
    pub student_id: String,
    /// Their name.
    pub student_name: String,
    /// Their admission number, or empty.
    pub admission_number: String,
    /// Their class, or empty.
    pub class_name: String,
    /// The day the stay began, `YYYY-MM-DD`.
    pub since: String,
}

/// A bed.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct HostelBed {
    /// The bed.
    pub id: String,
    /// Its number or name in the room.
    pub label: String,
    /// Whether it can be given out.
    pub active: bool,
    /// Who is in it now.
    pub occupant: Option<HostelOccupant>,
}

/// A room.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct HostelRoom {
    /// The room.
    pub id: String,
    /// Its number or name in the building.
    pub label: String,
    /// The floor.
    pub floor: i32,
    /// Whether its beds can be given out.
    pub active: bool,
    /// Its beds, in label order.
    pub beds: Vec<HostelBed>,
}

/// A building with its rooms and beds.
#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct HostelBuilding {
    /// The building.
    pub id: String,
    /// Its name.
    pub name: String,
    /// Its short code, upper case.
    pub code: String,
    /// The warden.
    pub warden_name: String,
    /// The warden's phone.
    pub warden_phone: String,
    /// Whether its rooms can be given out.
    pub active: bool,
    /// Its rooms by floor, then label.
    pub rooms: Vec<HostelRoom>,
    /// Beds that can be given out: active beds in active rooms of an active building.
    pub capacity: i64,
    /// Beds with someone in them.
    pub occupied: i64,
}

#[derive(FromRow)]
struct BuildingRow {
    id: String,
    name: String,
    code: String,
    warden_name: String,
    warden_phone: String,
    active: bool,
}

#[derive(FromRow)]
struct RoomRow {
    id: String,
    building_id: String,
    label: String,
    floor: i32,
    active: bool,
}

#[derive(FromRow)]
struct BedRow {
    id: String,
    room_id: String,
    label: String,
    active: bool,
}

#[derive(FromRow)]
struct OccupantRow {
    bed_id: String,
    allocation_id: String,
    student_id: String,
    first_name: String,
    last_name: String,
    admission_number: Option<String>,
    class_name: Option<String>,
    since: String,
}

pub(super) fn building_missing() -> AppError {
    ApiError::not_found("That building is not in the hostel.").into()
}

pub(super) fn room_missing() -> AppError {
    ApiError::not_found("That room is not in the hostel.").into()
}

pub(super) fn bed_missing() -> AppError {
    ApiError::not_found("That bed is not in the hostel.").into()
}

/// The buildings of this institution (or just `only`) with their rooms, beds and whoever is in
/// each bed. Four queries, however big.
pub(super) async fn buildings(
    conn: &mut PgConnection,
    workspace: &str,
    only: Option<&str>,
) -> Result<Vec<HostelBuilding>, sqlx::Error> {
    let buildings: Vec<BuildingRow> = sqlx::query_as(
        "select id, name, code, warden_name, warden_phone, active from hostel_building
          where workspace_id = $1 and ($2::text is null or id = $2) order by name, id",
    )
    .bind(workspace)
    .bind(only)
    .fetch_all(&mut *conn)
    .await?;
    let rooms: Vec<RoomRow> = sqlx::query_as(
        "select id, building_id, label, floor, active from hostel_room
          where workspace_id = $1 and ($2::text is null or building_id = $2) order by id",
    )
    .bind(workspace)
    .bind(only)
    .fetch_all(&mut *conn)
    .await?;
    let beds: Vec<BedRow> = sqlx::query_as(
        "select b.id, b.room_id, b.label, b.active from hostel_bed b
           join hostel_room r on r.id = b.room_id
          where b.workspace_id = $1 and ($2::text is null or r.building_id = $2) order by b.id",
    )
    .bind(workspace)
    .bind(only)
    .fetch_all(&mut *conn)
    .await?;
    let residents: Vec<OccupantRow> = sqlx::query_as(
        "select a.bed_id, a.id as allocation_id, s.id as student_id, s.first_name, s.last_name,
                s.admission_number, c.name as class_name, a.started_on::text as since
           from hostel_allocation a
           join student s on s.id = a.student_id
           left join school_class c on c.id = s.class_id
          where a.workspace_id = $1 and a.ended_on is null",
    )
    .bind(workspace)
    .fetch_all(conn)
    .await?;
    Ok(assemble(buildings, rooms, beds, residents))
}

fn assemble(
    buildings: Vec<BuildingRow>,
    rooms: Vec<RoomRow>,
    beds: Vec<BedRow>,
    residents: Vec<OccupantRow>,
) -> Vec<HostelBuilding> {
    let mut occupant_of: HashMap<String, HostelOccupant> = residents
        .into_iter()
        .map(|one| {
            (
                one.bed_id,
                HostelOccupant {
                    allocation_id: one.allocation_id,
                    student_id: one.student_id,
                    student_name: full_name(&one.first_name, Some(&one.last_name)),
                    admission_number: one.admission_number.unwrap_or_default(),
                    class_name: one.class_name.unwrap_or_default(),
                    since: one.since,
                },
            )
        })
        .collect();
    let mut beds_of: HashMap<String, Vec<HostelBed>> = HashMap::new();
    for bed in beds {
        beds_of.entry(bed.room_id).or_default().push(HostelBed {
            occupant: occupant_of.remove(&bed.id),
            id: bed.id,
            label: bed.label,
            active: bed.active,
        });
    }
    let mut rooms_of: HashMap<String, Vec<HostelRoom>> = HashMap::new();
    for room in rooms {
        let mut beds = beds_of.remove(&room.id).unwrap_or_default();
        beds.sort_by(|a, b| compare_names(&a.label, &b.label));
        rooms_of
            .entry(room.building_id)
            .or_default()
            .push(HostelRoom {
                id: room.id,
                label: room.label,
                floor: room.floor,
                active: room.active,
                beds,
            });
    }
    buildings
        .into_iter()
        .map(|building| {
            let mut rooms = rooms_of.remove(&building.id).unwrap_or_default();
            rooms.sort_by(|a, b| {
                a.floor
                    .cmp(&b.floor)
                    .then_with(|| compare_names(&a.label, &b.label))
            });
            let beds = rooms.iter().flat_map(|room| room.beds.iter());
            let capacity = if building.active {
                rooms
                    .iter()
                    .filter(|room| room.active)
                    .flat_map(|room| room.beds.iter())
                    .filter(|bed| bed.active)
                    .count()
            } else {
                0
            };
            let occupied = beds.filter(|bed| bed.occupant.is_some()).count();
            HostelBuilding {
                id: building.id,
                name: building.name,
                code: building.code,
                warden_name: building.warden_name,
                warden_phone: building.warden_phone,
                active: building.active,
                capacity: i64::try_from(capacity).unwrap_or(i64::MAX),
                occupied: i64::try_from(occupied).unwrap_or(i64::MAX),
                rooms,
            }
        })
        .collect()
}

/// One building as the screens read it; a building that was just written and cannot be read back is
/// a fault.
pub(super) async fn building(
    conn: &mut PgConnection,
    workspace: &str,
    id: &str,
) -> Result<HostelBuilding, AppError> {
    buildings(conn, workspace, Some(id))
        .await?
        .into_iter()
        .next()
        .ok_or_else(|| {
            tracing::error!(%id, "a hostel building could not be read back");
            ApiError::Internal.into()
        })
}

/// A building of this institution: its id.
pub(super) async fn owned_building(
    conn: &mut PgConnection,
    workspace: &str,
    id: &str,
) -> Result<(), AppError> {
    sqlx::query_scalar::<_, String>(
        "select id from hostel_building where workspace_id = $1 and id = $2",
    )
    .bind(workspace)
    .bind(id)
    .fetch_optional(conn)
    .await?
    .map(|_| ())
    .ok_or_else(building_missing)
}

/// A room of this institution: the building it is in.
pub(super) async fn owned_room(
    conn: &mut PgConnection,
    workspace: &str,
    id: &str,
) -> Result<String, AppError> {
    sqlx::query_scalar("select building_id from hostel_room where workspace_id = $1 and id = $2")
        .bind(workspace)
        .bind(id)
        .fetch_optional(conn)
        .await?
        .ok_or_else(room_missing)
}

/// A bed of this institution: the building it is in.
pub(super) async fn owned_bed(
    conn: &mut PgConnection,
    workspace: &str,
    id: &str,
) -> Result<String, AppError> {
    sqlx::query_scalar(
        "select r.building_id from hostel_bed b join hostel_room r on r.id = b.room_id
          where b.workspace_id = $1 and b.id = $2",
    )
    .bind(workspace)
    .bind(id)
    .fetch_optional(conn)
    .await?
    .ok_or_else(bed_missing)
}
