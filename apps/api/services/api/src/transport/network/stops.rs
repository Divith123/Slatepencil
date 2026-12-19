//! A route's stops, written a whole list at a time.

use std::collections::HashSet;

use domain_campus::transport::plan_stops;
use serde_json::Value;
use sqlx::PgConnection;
use uuid::Uuid;

/// Writes the stops a route is given. Whatever is not in the new list is gone. A stop the list
/// names by an id this route already has is changed in place, so the riders seated at it keep their
/// stop; any other id is ignored and the stop is new. It runs inside the route's transaction.
pub(in crate::transport) async fn write_stops(
    conn: &mut PgConnection,
    route: &str,
    workspace: &str,
    asked: Option<&Value>,
) -> Result<(), sqlx::Error> {
    let have: HashSet<String> =
        sqlx::query_scalar::<_, String>("select id from transport_stop where route_id = $1")
            .bind(route)
            .fetch_all(&mut *conn)
            .await?
            .into_iter()
            .collect();
    let plan = plan_stops(asked, &have);
    let kept: Vec<&str> = plan.iter().filter_map(|stop| stop.id.as_deref()).collect();
    sqlx::query("delete from transport_stop where route_id = $1 and not (id = any($2))")
        .bind(route)
        .bind(&kept)
        .execute(&mut *conn)
        .await?;
    for stop in &plan {
        if let Some(id) = &stop.id {
            sqlx::query(
                "update transport_stop set name = $2, position = $3, pickup_time = $4::time,
                        drop_time = $5::time, updated_at = now() at time zone 'utc'
                  where id = $1",
            )
            .bind(id)
            .bind(&stop.name)
            .bind(stop.position)
            .bind(&stop.pickup_time)
            .bind(&stop.drop_time)
            .execute(&mut *conn)
            .await?;
        } else {
            sqlx::query(
                "insert into transport_stop (id, workspace_id, route_id, name, position, pickup_time, drop_time)
                 values ($1, $2, $3, $4, $5, $6::time, $7::time)",
            )
            .bind(Uuid::new_v4().to_string())
            .bind(workspace)
            .bind(route)
            .bind(&stop.name)
            .bind(stop.position)
            .bind(&stop.pickup_time)
            .bind(&stop.drop_time)
            .execute(&mut *conn)
            .await?;
        }
    }
    Ok(())
}
