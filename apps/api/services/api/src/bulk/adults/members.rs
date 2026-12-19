//! People to invite to the institution, each with a role, from a file. An invitation is an email,
//! so the write keeps the invitation and announces it; a worker sends the mail.

use std::collections::HashSet;
use std::future::Future;

use authz::roles::{DEFAULT_ROLE, ROLES, role_label};
use domain_operations::{
    bulk::{INVITES_MAX_ROWS, InviteRole, ParsedInviteRow, RowProblem, invite_row, plan_invites},
    integrations::{api_keys::hash_key, tokens::link_token},
};
use persistence::outbox::{self, NewEvent};
use serde_json::{Value, json};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::bulk::engine::run::{Importer, Planned};
use crate::{
    error::AppError,
    extract::access::Access,
    integrations::security::secrets::{random_bytes, seal},
};

/// The days an invitation can be accepted.
const INVITATION_DAYS: i32 = 7;
/// What the outbox announces when an invitation is made or sent again.
pub(in crate::bulk) const INVITATION_TOPIC: &str = "invitation.sent";

/// People to invite from spreadsheet rows. Nothing is written by a check.
pub(in crate::bulk) struct Members {
    /// The server's secret, which seals each invitation token on its way to the mail worker.
    pub secret: String,
}

fn assignable() -> Vec<InviteRole<'static>> {
    ROLES
        .iter()
        .filter(|role| role.assignable)
        .map(|role| InviteRole {
            id: role.id,
            label: role.label,
        })
        .collect()
}

impl Importer for Members {
    type Setup = ();
    type Row = ParsedInviteRow;
    type Plan = Vec<ParsedInviteRow>;
    const KIND: &'static str = "members";
    const NOUN: &'static str = "people";
    const MAX_ROWS: usize = INVITES_MAX_ROWS;
    const RACED: &'static str = "Someone changed the members while this ran. Try again.";
    const RECORDED: bool = false;

    fn setup(
        &self,
        _: &mut PgConnection,
        _: &Access,
    ) -> impl Future<Output = Result<(), AppError>> + Send {
        std::future::ready(Ok(()))
    }

    fn parse(&self, (): &(), raw: &Value, index: usize, _: i64) -> Result<Self::Row, RowProblem> {
        invite_row(raw, index, &assignable(), DEFAULT_ROLE)
    }

    async fn plan(
        &self,
        conn: &mut PgConnection,
        access: &Access,
        (): &(),
        rows: Vec<Self::Row>,
    ) -> Result<Planned<Self::Plan>, AppError> {
        let emails: Vec<String> = rows.iter().map(|r| r.email.clone()).collect();
        let members: Vec<String> = sqlx::query_scalar(
            "select lower(u.email) from workspace_member m join \"user\" u on u.id = m.user_id
              where m.workspace_id = $1 and lower(u.email) = any($2)",
        )
        .bind(&access.workspace_id)
        .bind(&emails)
        .fetch_all(&mut *conn)
        .await?;
        let plan = plan_invites(&rows, &members.into_iter().collect::<HashSet<_>>());
        Ok(Planned {
            valid: plan.to_invite.len(),
            to_create: plan.to_invite.len(),
            to_write: plan.to_invite.len(),
            already_there: plan.already_there,
            problems: plan.problems,
            data: plan.to_invite,
        })
    }

    async fn write(
        &self,
        conn: &mut PgConnection,
        access: &Access,
        people: &Self::Plan,
    ) -> Result<usize, AppError> {
        for person in people {
            let token = link_token(&random_bytes(32));
            let inserted: bool = sqlx::query_scalar(
                "insert into workspace_invitation (id, workspace_id, email, role, token_hash, invited_by, expires_at, last_sent_at)
                 values ($1, $2, $3, $4, $5, $6, (now() at time zone 'utc') + make_interval(days => $7), now() at time zone 'utc')
                 on conflict (workspace_id, email) do update
                    set role = excluded.role, token_hash = excluded.token_hash, invited_by = excluded.invited_by,
                        expires_at = excluded.expires_at, last_sent_at = excluded.last_sent_at
                 returning (xmax = 0)",
            )
            .bind(Uuid::new_v4().to_string())
            .bind(&access.workspace_id)
            .bind(&person.email)
            .bind(&person.role)
            .bind(hash_key(&token))
            .bind(&access.user.id)
            .bind(INVITATION_DAYS)
            .fetch_one(&mut *conn)
            .await?;
            let label = role_label(&person.role);
            let summary = if inserted {
                format!("invited {} as {label}", person.email)
            } else {
                format!("sent the invitation again to {} as {label}", person.email)
            };
            sqlx::query(
                "insert into security_event (id, workspace_id, kind, summary, details, actor_id, actor_name)
                 values ($1, $2, $3, $4, $5, $6, $7)",
            )
            .bind(Uuid::new_v4().to_string())
            .bind(&access.workspace_id)
            .bind(if inserted { "invitation.sent" } else { "invitation.resent" })
            .bind(summary)
            .bind(sqlx::types::Json(json!({"email": person.email, "role": person.role})))
            .bind(&access.user.id)
            .bind(&access.user.name)
            .execute(&mut *conn)
            .await?;
            let sealed = seal(&token, &self.secret)
                .map_err(|_| AppError(api_contract::ApiError::Internal))?;
            outbox::enqueue(
                conn,
                &NewEvent {
                    workspace_id: &access.workspace_id,
                    topic: INVITATION_TOPIC,
                    aggregate_type: "workspace_invitation",
                    aggregate_id: &person.email,
                    payload: &json!({
                        "email": person.email,
                        "role": person.role,
                        "inviterName": access.user.name,
                        "expiresInDays": INVITATION_DAYS,
                        "sealedToken": sealed,
                    }),
                },
            )
            .await?;
        }
        Ok(people.len())
    }
}
