//! Holding the beds a change would affect, and refusing a change that would strand a resident or
//! lose the history of who slept where.

use api_contract::ApiError;
use sqlx::PgConnection;

use crate::error::AppError;

/// Which beds a change reaches.
#[derive(Debug, Clone, Copy)]
pub(in crate::hostel) enum Scope {
    /// Every bed in every room of a building.
    Building,
    /// Every bed of a room.
    Room,
    /// One bed.
    Bed,
}

impl Scope {
    const fn filter(self) -> &'static str {
        match self {
            Self::Building => "r.building_id = $2",
            Self::Room => "b.room_id = $2",
            Self::Bed => "b.id = $2",
        }
    }
}

/// Takes hold of the beds a scope picks out, the same lock a check-in takes, so nobody can be given
/// one of them while this decides.
async fn hold(
    conn: &mut PgConnection,
    workspace: &str,
    scope: Scope,
    id: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query(sqlx::AssertSqlSafe(format!(
        "select b.id from hostel_bed b join hostel_room r on r.id = b.room_id
          where b.workspace_id = $1 and {} for update of b",
        scope.filter()
    )))
    .bind(workspace)
    .bind(id)
    .fetch_all(conn)
    .await?;
    Ok(())
}

/// How many stays, ended or not (`current` limits it to those not ended), sit under the beds a
/// scope picks out.
async fn stays(
    conn: &mut PgConnection,
    workspace: &str,
    scope: Scope,
    id: &str,
    current: bool,
) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
        "select count(*) from hostel_allocation a
           join hostel_bed b on b.id = a.bed_id
           join hostel_room r on r.id = b.room_id
          where a.workspace_id = $1 and {} and ($3 = false or a.ended_on is null)",
        scope.filter()
    )))
    .bind(workspace)
    .bind(id)
    .bind(current)
    .fetch_one(conn)
    .await
}

/// Holds the beds, then refuses if any of them has someone in it.
pub(in crate::hostel) async fn refuse_while_occupied(
    conn: &mut PgConnection,
    workspace: &str,
    scope: Scope,
    id: &str,
    message: &'static str,
) -> Result<(), AppError> {
    hold(conn, workspace, scope, id).await?;
    if stays(conn, workspace, scope, id, true).await? > 0 {
        return Err(ApiError::conflict("occupied", message).into());
    }
    Ok(())
}

/// Holds the beds, then refuses if any of them has ever housed anyone.
pub(in crate::hostel) async fn refuse_if_housed(
    conn: &mut PgConnection,
    workspace: &str,
    scope: Scope,
    id: &str,
    message: &'static str,
) -> Result<(), AppError> {
    hold(conn, workspace, scope, id).await?;
    if stays(conn, workspace, scope, id, false).await? > 0 {
        return Err(ApiError::conflict("housed", message).into());
    }
    Ok(())
}
