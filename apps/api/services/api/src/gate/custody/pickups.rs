//! Who may collect which child, and who may not: the reads. This is the safeguarding half of the
//! gate: it is kept by the people who answer for it, and the officer at the gate only ever reads
//! its result for the child in front of them.

use std::collections::HashMap;

use axum::{Json, extract::State};
use persistence::tenant::TenantTx;
use serde::Serialize;
use utoipa::ToSchema;

use crate::gate::{
    clock::here,
    custody::permission_input,
    custody::permission_model::{
        PermissionRow, PickupChild, PickupGuardian, PickupPermission, permission_select,
    },
    handover::students::find_active,
    policy::PickupsView,
};
use crate::{
    error::AppError,
    extract::access::Permitted,
    http::{Page, PageBounds, Params, like_pattern, query_object, search_text},
    state::AppState,
};

/// A page of permissions.
#[derive(Debug, Serialize, ToSchema)]
pub struct PickupPermissionList {
    /// The permissions on this page: bars first within each child.
    pub permissions: Vec<PickupPermission>,
    /// How many match in all.
    pub total: i64,
}

/// Children to give a permission to.
#[derive(Debug, Serialize, ToSchema)]
pub struct PickupChildList {
    /// At most 20 children, with their guardians.
    pub children: Vec<PickupChild>,
}

/// Who may, and who may not, collect each child.
#[utoipa::path(
    get,
    path = "/v1/pickups/permissions",
    tag = "gate",
    params(
        ("studentId" = Option<String>, Query, description = "Only this child"),
        ("q" = Option<String>, Query, description = "A child's name or admission number, or the name of the person"),
        ("show" = Option<String>, Query, description = "`current` (the default) leaves out the withdrawn ones; `all`"),
        ("limit" = Option<i64>, Query, description = "1 to 200, default 100"),
        ("offset" = Option<i64>, Query, description = "Rows to skip"),
    ),
    responses(
        (status = 200, body = PickupPermissionList),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::gate) async fn permissions(
    State(state): State<AppState>,
    access: Permitted<PickupsView>,
    params: Params,
) -> Result<Json<PickupPermissionList>, AppError> {
    let query = permission_input::permissions_query(&query_object(&params))?;
    let page = Page::read(
        params.get("limit"),
        params.get("offset"),
        PageBounds::default(),
    );
    let text = search_text(query.text("q"));
    let pattern = (!text.is_empty()).then(|| like_pattern(&text));
    let all = query.text("show") == Some("all");
    let filter = "p.workspace_id = $1 and ($2::text is null or p.student_id = $2)
        and ($3 or p.revoked_at is null)
        and ($4::text is null or lower(concat_ws(' ', s.first_name, s.last_name)) like $4
             or lower(coalesce(s.admission_number, '')) like $4 or lower(p.person_name) like $4)";
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let now = here(conn, &access.workspace_id).await?.now;
    // Bars first: they are the ones that must not be missed.
    let rows: Vec<PermissionRow> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "{} where {filter}
          order by s.first_name, s.last_name, case p.effect when 'deny' then 0 else 1 end,
                   p.created_at desc, p.id
          limit $5 offset $6",
        permission_select()
    )))
    .bind(&access.workspace_id)
    .bind(query.text("studentId"))
    .bind(all)
    .bind(&pattern)
    .bind(page.limit)
    .bind(page.offset)
    .fetch_all(&mut *conn)
    .await?;
    let total = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
        "select count(*) from gate_pickup_permission p join student s on s.id = p.student_id where {filter}"
    )))
    .bind(&access.workspace_id)
    .bind(query.text("studentId"))
    .bind(all)
    .bind(&pattern)
    .fetch_one(conn)
    .await?;
    Ok(Json(PickupPermissionList {
        permissions: rows.into_iter().map(|r| r.into_permission(&now)).collect(),
        total,
    }))
}

/// Children to give a permission to, with their guardians.
#[utoipa::path(
    get,
    path = "/v1/pickups/children",
    tag = "gate",
    params(("q" = Option<String>, Query, description = "A name or admission number (at most 80 characters)")),
    responses(
        (status = 200, body = PickupChildList),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::gate) async fn children(
    State(state): State<AppState>,
    access: Permitted<PickupsView>,
    params: Params,
) -> Result<Json<PickupChildList>, AppError> {
    let query = permission_input::children_query(&query_object(&params))?;
    let text = search_text(query.text("q"));
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let found = find_active(conn, &access.workspace_id, &text, 20).await?;
    if found.is_empty() {
        return Ok(Json(PickupChildList {
            children: Vec::new(),
        }));
    }
    let ids: Vec<String> = found.iter().map(|c| c.id.clone()).collect();
    let guardians: Vec<(String, PickupGuardian)> = {
        let rows: Vec<(String, String, String, String, String)> = sqlx::query_as(
            "select g.student_id, g.id, g.name, g.relation, g.phone from guardian g
              where g.student_id = any($1) order by g.is_primary desc, g.name asc, g.id",
        )
        .bind(&ids)
        .fetch_all(conn)
        .await?;
        rows.into_iter()
            .map(|(student, id, name, relation, phone)| {
                (
                    student,
                    PickupGuardian {
                        id,
                        name,
                        relation,
                        phone,
                    },
                )
            })
            .collect()
    };
    let mut by_child: HashMap<String, Vec<PickupGuardian>> = HashMap::new();
    for (student, guardian) in guardians {
        by_child.entry(student).or_default().push(guardian);
    }
    let children = found
        .iter()
        .map(|child| PickupChild {
            id: child.id.clone(),
            name: child.name(),
            admission_number: child.admission_number.clone().unwrap_or_default(),
            class_name: child.class_name.clone().unwrap_or_default(),
            guardians: by_child.remove(&child.id).unwrap_or_default(),
        })
        .collect();
    Ok(Json(PickupChildList { children }))
}
