//! The roster of one institution, shaped after `OneRoster` 1.2 Rostering. Every query is scoped to
//! the institution the key belongs to. Each kind of record is listed oldest change first, which is
//! the order a sync reads it in.

use domain_operations::integrations::roster::RosterFilter;
use serde_json::Value;
use sqlx::PgConnection;

use super::shape::shape;

macro_rules! updated {
    ($column:literal) => {
        concat!(
            "to_char(",
            $column,
            ", 'YYYY-MM-DD\"T\"HH24:MI:SS.MS\"Z\"') as updated"
        )
    };
}

/// One kind of record the roster lists.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Source {
    Organisations,
    Classes,
    Years,
    Periods,
    Students,
    Guardians,
    /// Staff who teach, or (with `false`) everyone who works there.
    Staff {
        teaching: bool,
    },
    Enrollments,
}

struct Spec {
    select: &'static str,
    from: &'static str,
    /// Always has `$1`, the institution.
    scope: &'static str,
    /// Whether a record is still in use.
    active: &'static str,
}

impl Spec {
    const UPDATED: &'static str = "x.updated_at";
    const ID: &'static str = "x.id";
}

const ORGANISATIONS: Spec = Spec {
    select: concat!("x.id, ", updated!("x.updated_at"), ", x.name, x.code"),
    from: "workspace x",
    scope: "x.id = $1",
    active: "true",
};

const CLASSES: Spec = Spec {
    select: concat!("x.id, ", updated!("x.updated_at"), ", x.name"),
    from: "school_class x",
    scope: "x.workspace_id = $1",
    active: "true",
};

const YEARS: Spec = Spec {
    select: concat!(
        "x.id, ",
        updated!("x.updated_at"),
        ", x.name, x.start_date::text as start_date, x.end_date::text as end_date"
    ),
    from: "academic_year x",
    scope: "x.workspace_id = $1",
    active: "true",
};

const PERIODS: Spec = Spec {
    select: concat!(
        "x.id, ",
        updated!("x.updated_at"),
        ", x.name, x.type as kind, x.academic_year_id as year_id, x.start_date::text as start_date,
          x.end_date::text as end_date, y.end_date::text as year_end"
    ),
    from: "academic_period x join academic_year y on y.id = x.academic_year_id",
    scope: "y.workspace_id = $1",
    active: "true",
};

const STUDENTS: Spec = Spec {
    select: concat!(
        "x.id, ",
        updated!("x.updated_at"),
        ", x.status, x.admission_number, x.first_name, x.last_name"
    ),
    from: "student x",
    scope: "x.workspace_id = $1",
    active: "x.status = 'active'",
};

const GUARDIANS: Spec = Spec {
    select: concat!(
        "x.id, ",
        updated!("x.updated_at"),
        ", s.status, x.name, x.email, x.phone, x.student_id"
    ),
    from: "guardian x join student s on s.id = x.student_id",
    scope: "s.workspace_id = $1",
    active: "s.status = 'active'",
};

const STAFF: Spec = Spec {
    select: concat!(
        "x.id, ",
        updated!("x.updated_at"),
        ", x.status, x.employee_id, x.first_name, x.last_name, x.category, x.email, x.phone"
    ),
    from: "staff_member x",
    scope: "x.workspace_id = $1",
    active: "x.status <> 'left'",
};

const TEACHERS: Spec = Spec {
    scope: "x.workspace_id = $1 and x.category = 'teaching'",
    ..STAFF
};

const ENROLLMENTS: Spec = Spec {
    select: concat!(
        "x.id, ",
        updated!("x.updated_at"),
        ", x.status, x.class_id, x.admission_date::text as admission_date"
    ),
    from: "student x",
    scope: "x.workspace_id = $1 and x.class_id is not null",
    active: "x.status = 'active'",
};

fn spec(source: Source) -> Spec {
    match source {
        Source::Organisations => ORGANISATIONS,
        Source::Classes => CLASSES,
        Source::Years => YEARS,
        Source::Periods => PERIODS,
        Source::Students => STUDENTS,
        Source::Guardians => GUARDIANS,
        Source::Staff { teaching: true } => TEACHERS,
        Source::Staff { teaching: false } => STAFF,
        Source::Enrollments => ENROLLMENTS,
    }
}

/// The conditions a filter adds, as SQL over `$2`, `$3` and `$4`.
fn conditions(spec: &Spec, filter: &RosterFilter) -> String {
    let op = |inclusive: bool, greater: bool| match (greater, inclusive) {
        (true, true) => ">=",
        (true, false) => ">",
        (false, true) => "<=",
        (false, false) => "<",
    };
    let moment = |n: &str| format!("(timestamp 'epoch' + {n}::bigint * interval '1 millisecond')");
    let after = op(filter.after.is_some_and(|b| b.inclusive), true);
    let before = op(filter.before.is_some_and(|b| b.inclusive), false);
    format!(
        " and ($2::bigint is null or {u} {after} {a}) and ($3::bigint is null or {u} {before} {b})
          and ($4::bool is null or ({active}) = $4::bool)",
        u = Spec::UPDATED,
        a = moment("$2"),
        b = moment("$3"),
        active = spec.active,
    )
}

fn wants_active(filter: &RosterFilter) -> Option<bool> {
    filter.status.map(|s| (s.is == "active") != s.not)
}

/// How many records of this kind match.
pub(super) async fn count(
    conn: &mut PgConnection,
    source: Source,
    workspace: &str,
    filter: &RosterFilter,
) -> Result<i64, sqlx::Error> {
    let s = spec(source);
    sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
        "select count(*) from {} where {}{}",
        s.from,
        s.scope,
        conditions(&s, filter)
    )))
    .bind(workspace)
    .bind(filter.after.map(|b| b.at_ms))
    .bind(filter.before.map(|b| b.at_ms))
    .bind(wants_active(filter))
    .fetch_one(conn)
    .await
}

/// A window onto the records of this kind that match, oldest change first.
pub(super) async fn page(
    conn: &mut PgConnection,
    source: Source,
    workspace: &str,
    base: &str,
    filter: &RosterFilter,
    window: (i64, i64),
) -> Result<Vec<Value>, sqlx::Error> {
    let s = spec(source);
    let rows = sqlx::query(sqlx::AssertSqlSafe(format!(
        "select {} from {} where {}{} order by {}, {} offset $5 limit $6",
        s.select,
        s.from,
        s.scope,
        conditions(&s, filter),
        Spec::UPDATED,
        Spec::ID
    )))
    .bind(workspace)
    .bind(filter.after.map(|b| b.at_ms))
    .bind(filter.before.map(|b| b.at_ms))
    .bind(wants_active(filter))
    .bind(window.0)
    .bind(window.1)
    .fetch_all(conn)
    .await?;
    rows.iter()
        .map(|row| shape(source, row, workspace, base))
        .collect()
}

/// One record by its `sourcedId`, whatever its status.
pub(super) async fn one(
    conn: &mut PgConnection,
    source: Source,
    workspace: &str,
    base: &str,
    id: &str,
) -> Result<Option<Value>, sqlx::Error> {
    let s = spec(source);
    let (lookup, class) = match source {
        Source::Enrollments => {
            let mut parts = id.split(':');
            (
                parts.next().unwrap_or_default().to_owned(),
                Some(parts.next().unwrap_or_default().to_owned()),
            )
        }
        _ => (id.to_owned(), None),
    };
    let extra = if class.is_some() {
        " and x.class_id = $3"
    } else {
        ""
    };
    let row = sqlx::query(sqlx::AssertSqlSafe(format!(
        "select {} from {} where {} and {} = $2{extra}",
        s.select,
        s.from,
        s.scope,
        Spec::ID
    )))
    .bind(workspace)
    .bind(&lookup);
    let row = match &class {
        Some(c) => row.bind(c),
        None => row,
    }
    .fetch_optional(conn)
    .await?;
    row.map(|r| shape(source, &r, workspace, base)).transpose()
}
