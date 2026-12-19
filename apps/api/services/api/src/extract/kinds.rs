//! The other ways a route can ask who is calling, besides a permission: any signed-in account, a
//! member of any role, the school's staff, and a parent in the portal.
//!
//! These are the legacy `@SignedIn()`, `@StaffUser()`, `@Member()`, `@Staff()` and `@ParentOnly()`.
//! A handler that takes none of them (and no [`Permitted`](super::access::Permitted)) is public.

use api_contract::ApiError;
use axum::{extract::FromRequestParts, http::request::Parts};
use domain_core::names::compare_names;
use serde::Serialize;
use sqlx::FromRow;
use utoipa::ToSchema;

use super::access::{
    Access, SessionUser, resolve_member, resolve_staff, resolve_staff_user, session_user,
};
use crate::{error::AppError, state::AppState};

macro_rules! extractor {
    ($(#[$doc:meta])* $name:ident($inner:ty) via $resolve:path) => {
        $(#[$doc])*
        #[derive(Debug, Clone)]
        pub struct $name(pub $inner);

        impl FromRequestParts<AppState> for $name {
            type Rejection = AppError;

            async fn from_request_parts(
                parts: &mut Parts,
                state: &AppState,
            ) -> Result<Self, Self::Rejection> {
                Ok(Self($resolve(state, parts).await?))
            }
        }

        impl std::ops::Deref for $name {
            type Target = $inner;

            fn deref(&self) -> &$inner {
                &self.0
            }
        }
    };
}

extractor!(
    /// Any signed-in account, whether or not it belongs to an institution yet (`@SignedIn()`).
    SignedIn(SessionUser) via session_user
);
extractor!(
    /// A signed-in account that is not a parent in the portal (`@StaffUser()`).
    StaffUser(SessionUser) via resolve_staff_user
);
extractor!(
    /// A member of the institution they are working in, whatever their role (`@Member()`).
    Member(Access) via resolve_member
);
extractor!(
    /// A member of the institution who is not a parent (`@Staff()`).
    Staff(Access) via resolve_staff
);

/// A student a parent may see, with how the parent is related to them.
#[derive(Debug, Clone, Serialize, ToSchema, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct Child {
    /// The student.
    pub id: String,
    /// Given names.
    pub first_name: String,
    /// Family name.
    pub last_name: String,
    /// Admission number, if any.
    pub admission_number: Option<String>,
    /// Class, if any.
    pub class_id: Option<String>,
    /// Section, if any.
    pub section_id: Option<String>,
    /// Class name, if any.
    pub class_name: Option<String>,
    /// Section name, if any.
    pub section_name: Option<String>,
    /// `active`, `former` or `graduated`; a student who left stays visible to their parents.
    pub status: String,
    /// How the guardian record relates them.
    pub relation: String,
}

/// A signed-in parent: who they are, the institution they belong to and the students they may see
/// (`@ParentOnly()`).
///
/// The link between a parent's account and a child is the address on the child's guardian record,
/// which the parent proves they own by opening the invitation mailed there. Change or clear the
/// address on the student and the access ends.
#[derive(Debug, Clone)]
pub struct Parent {
    /// The institution membership the parent is acting under.
    pub access: Access,
    /// The verified address of the account.
    pub email: String,
    /// The students whose guardian record carries that address, by name.
    pub children: Vec<Child>,
}

impl Parent {
    /// One of the parent's own children. Anyone else's student is reported as not found, never as
    /// forbidden.
    ///
    /// # Errors
    ///
    /// 404 for a student who is not this parent's child.
    pub fn own_child(&self, student_id: &str) -> Result<&Child, ApiError> {
        self.children
            .iter()
            .find(|c| c.id == student_id)
            .ok_or_else(|| ApiError::not_found("That {person} was not found."))
    }
}

impl std::ops::Deref for Parent {
    type Target = Access;

    fn deref(&self) -> &Access {
        &self.access
    }
}

impl Parent {
    /// The parent behind an already-resolved member of the institution.
    ///
    /// # Errors
    ///
    /// 403 for a member who is not a parent, or whose address is not verified.
    pub async fn of(state: &AppState, access: Access) -> Result<Self, AppError> {
        if !authz::roles::is_portal_role(&access.role) {
            return Err(ApiError::Forbidden("That is for {parent.many}.".to_owned()).into());
        }
        let account: Option<(String, bool)> =
            sqlx::query_as(r#"select email, email_verified from "user" where id = $1"#)
                .bind(&access.user.id)
                .fetch_optional(&state.pool)
                .await?;
        let Some((email, true)) = account else {
            return Err(ApiError::Forbidden("Verify your email address first.".to_owned()).into());
        };
        let children = children_of(state, &access.workspace_id, &email).await?;
        Ok(Self {
            access,
            email,
            children,
        })
    }
}

impl FromRequestParts<AppState> for Parent {
    type Rejection = AppError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let access = resolve_member(state, parts).await?;
        Self::of(state, access).await
    }
}

async fn children_of(
    state: &AppState,
    workspace_id: &str,
    email: &str,
) -> Result<Vec<Child>, sqlx::Error> {
    let key = email.trim().to_lowercase();
    if key.is_empty() {
        return Ok(Vec::new());
    }
    let mut tx = persistence::tenant::TenantTx::begin(&state.pool, workspace_id).await?;
    let rows: Vec<Child> = sqlx::query_as(
        "select s.id, s.first_name, s.last_name, s.admission_number, s.class_id, s.section_id,
                c.name as class_name, sec.name as section_name, s.status, g.relation
           from guardian g
           join student s on s.id = g.student_id
           left join school_class c on c.id = s.class_id
           left join class_section sec on sec.id = s.section_id
          where s.workspace_id = $1 and lower(trim(g.email)) = $2
          order by s.first_name, s.last_name, s.id",
    )
    .bind(workspace_id)
    .bind(&key)
    .fetch_all(tx.conn())
    .await?;
    // Two guardian records on one student may share an address; the child is still one child.
    let mut seen = std::collections::HashSet::new();
    let mut kids: Vec<Child> = rows
        .into_iter()
        .filter(|c| seen.insert(c.id.clone()))
        .collect();
    kids.sort_by(|a, b| {
        compare_names(&a.first_name, &b.first_name)
            .then_with(|| compare_names(&a.last_name, &b.last_name))
            .then_with(|| a.id.cmp(&b.id))
    });
    Ok(kids)
}
