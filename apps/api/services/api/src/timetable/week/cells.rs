//! Who is where in a period of a weekday: the questions a lesson or a cover must answer before it
//! is set. Each runs inside the transaction that holds the period (`model::lock_period`).

use sqlx::PgConnection;

use crate::error::AppError;
use crate::timetable::week::place::{ClassPlace, place_name};

/// Where else a room is used in a period of a weekday, by its name ignoring case; `None` when it
/// is free or no room is named.
pub(in crate::timetable) async fn room_taken_by(
    conn: &mut PgConnection,
    workspace: &str,
    place: &ClassPlace,
    cell: (&str, &str),
    room: &str,
) -> Result<Option<String>, AppError> {
    if room.is_empty() {
        return Ok(None);
    }
    let other: Option<(String, Option<String>)> = sqlx::query_as(
        "select c.name, sec.name
           from timetable_entry e
           join school_class c on c.id = e.class_id
           left join class_section sec on sec.id = e.section_id
          where e.workspace_id = $1 and e.day = $2 and e.period_id = $3 and lower(e.room) = lower($4)
            and not (e.class_id = $5 and coalesce(e.section_id, '') = $6)
          order by c.position, c.name, sec.name, e.id limit 1",
    )
    .bind(workspace)
    .bind(cell.0)
    .bind(cell.1)
    .bind(room)
    .bind(&place.class_id)
    .bind(place.section_id.as_deref().unwrap_or_default())
    .fetch_optional(conn)
    .await?;
    Ok(other.map(|(class, section)| place_name(&class, section.as_deref())))
}

/// The first date from `from` on which a member covers a lesson in a period of a weekday, and
/// where, so a weekly lesson is not given to someone already booked to be elsewhere then.
pub(in crate::timetable) async fn cover_held_by(
    conn: &mut PgConnection,
    workspace: &str,
    member: &str,
    cell: (&str, &str),
    from: &str,
) -> Result<Option<(String, String)>, AppError> {
    let found: Option<(String, String, Option<String>)> = sqlx::query_as(
        "select cv.date::text, c.name, sec.name
           from timetable_cover cv
           join school_class c on c.id = cv.class_id
           left join class_section sec on sec.id = cv.section_id
          where cv.workspace_id = $1 and cv.substitute_id = $2 and cv.day = $3 and cv.period_id = $4
            and cv.date >= $5::date
          order by cv.date limit 1",
    )
    .bind(workspace)
    .bind(member)
    .bind(cell.0)
    .bind(cell.1)
    .bind(from)
    .fetch_optional(conn)
    .await?;
    Ok(found.map(|(date, class, section)| (date, place_name(&class, section.as_deref()))))
}

/// Who a member is and where they teach in a period of a weekday, other than at `except`; `None`
/// when they have no lesson then.
pub(in crate::timetable) async fn teaching_then(
    conn: &mut PgConnection,
    workspace: &str,
    member: &str,
    cell: (&str, &str),
    except: &ClassPlace,
) -> Result<Option<(String, String)>, AppError> {
    let other: Option<(String, Option<String>, String)> = sqlx::query_as(
        "select c.name, sec.name, u.name
           from timetable_entry e
           join school_class c on c.id = e.class_id
           left join class_section sec on sec.id = e.section_id
           join workspace_member m on m.id = e.teacher_id
           join \"user\" u on u.id = m.user_id
          where e.workspace_id = $1 and e.teacher_id = $2 and e.day = $3 and e.period_id = $4
            and not (e.class_id = $5 and coalesce(e.section_id, '') = $6)
          order by c.position, c.name, sec.name, e.id limit 1",
    )
    .bind(workspace)
    .bind(member)
    .bind(cell.0)
    .bind(cell.1)
    .bind(&except.class_id)
    .bind(except.section_id.as_deref().unwrap_or_default())
    .fetch_optional(conn)
    .await?;
    Ok(other.map(|(class, section, name)| (name, place_name(&class, section.as_deref()))))
}
