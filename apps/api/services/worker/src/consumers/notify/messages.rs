//! The email that tells a parent a message is waiting in the portal.
//!
//! The API writes one `message_delivery` row per adult and channel inside the transaction that
//! keeps the message; an `email` row waits with neither `accepted_at` nor `failed_at`. The legacy
//! sent those mails straight after the commit and wrote down what the provider said. Here a worker
//! does it, in two parts:
//!
//! - [`MessageEmailSweep`] runs every few seconds under a database lock, finds messages that still
//!   have mail waiting and announces each once (`message.email`), unless the API already has.
//! - [`MessageEmails`] takes the announcement and mails the rows that wait. Each row ends in one of
//!   two states, as in the legacy: `accepted_at` with the provider's id, or `failed_at` with the
//!   reason (the first 300 characters, as the legacy kept). A provider that is down is retried with a growing delay;
//!   on the last attempt the rows that could not be sent are written down as failed.

use std::{sync::Arc, time::Duration};

use domain_operations::mail::{MessageNotice, link_on};
use integration::mail::{MailError, Message};
use jobs::{
    HandleFuture, Handler, JobError, Leased,
    schedule::{Context, Task, TaskFuture},
};
use serde::Deserialize;

use crate::consumers::{
    Deps, db,
    mail::people::{Institution, institution},
    read,
};

/// What the topic of the announcement is called.
pub const TOPIC: &str = "message.email";
/// How long a message whose announcement was set aside is left alone before it is announced again.
const COOLING_OFF: &str = "1 hour";

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Payload {
    message_id: String,
}

/// What the portal page of the conversation needs.
#[derive(sqlx::FromRow)]
struct Context_ {
    conversation_id: String,
    urgent: bool,
    needs_acknowledgement: bool,
    first_name: Option<String>,
    last_name: Option<String>,
}

/// An email that waits.
#[derive(sqlx::FromRow)]
struct Waiting {
    id: String,
    email: Option<String>,
}

/// The child's name as the portal shows it: the first name and the last, whichever there are.
fn child_name(first: Option<&str>, last: Option<&str>) -> String {
    [first.unwrap_or_default(), last.unwrap_or_default()]
        .into_iter()
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

/// Mails the rows of one message that wait.
pub struct MessageEmails(Arc<Deps>);

impl MessageEmails {
    /// A consumer sharing `deps`.
    #[must_use]
    pub const fn new(deps: Arc<Deps>) -> Self {
        Self(deps)
    }

    async fn settle(&self, id: &str, sent: Option<&str>, failure: &str) -> Result<(), JobError> {
        let query = if sent.is_some() {
            "update message_delivery set accepted_at = now() at time zone 'utc', provider_id = $2
              where id = $1 and accepted_at is null and failed_at is null"
        } else {
            "update message_delivery set failed_at = now() at time zone 'utc', failure = left($2, 300)
              where id = $1 and accepted_at is null and failed_at is null"
        };
        sqlx::query(query)
            .bind(id)
            .bind(sent.unwrap_or(failure))
            .execute(&self.0.pool)
            .await
            .map(|_| ())
            .map_err(|e| db(&e))
    }

    async fn run(&self, event: &Leased) -> Result<(), JobError> {
        let deps = &*self.0;
        let payload: Payload = read(event)?;
        let waiting: Vec<Waiting> = sqlx::query_as(
            r#"select d.id, trim(u.email) as email
                 from message_delivery d
                 join conversation_message cm on cm.id = d.message_id
                 join conversation c on c.id = cm.conversation_id
                 left join "user" u on u.id = d.recipient_user_id
                where d.message_id = $1 and c.workspace_id = $2 and d.channel = 'email'
                  and d.accepted_at is null and d.failed_at is null
                order by d.created_at, d.id"#,
        )
        .bind(&payload.message_id)
        .bind(&event.workspace_id)
        .fetch_all(&deps.pool)
        .await
        .map_err(|e| db(&e))?;
        if waiting.is_empty() {
            return Ok(());
        }
        let about: Context_ = sqlx::query_as(
            "select c.id as conversation_id, cm.urgent, cm.needs_acknowledgement, s.first_name, s.last_name
               from conversation_message cm join conversation c on c.id = cm.conversation_id
               left join student s on s.id = c.student_id
              where cm.id = $1 and c.workspace_id = $2",
        )
        .bind(&payload.message_id)
        .bind(&event.workspace_id)
        .fetch_one(&deps.pool)
        .await
        .map_err(|e| db(&e))?;
        let Some(school) = institution(&deps.pool, &event.workspace_id)
            .await
            .map_err(|e| db(&e))?
        else {
            return Err(JobError::Permanent("the institution is gone".to_owned()));
        };
        self.send_all(event, &waiting, &about, &school).await
    }

    async fn send_all(
        &self,
        event: &Leased,
        waiting: &[Waiting],
        about: &Context_,
        school: &Institution,
    ) -> Result<(), JobError> {
        let deps = &*self.0;
        let child = child_name(about.first_name.as_deref(), about.last_name.as_deref());
        let url = link_on(
            &deps.web_url,
            &format!("/portal/messages/{}", about.conversation_id),
        );
        let page = MessageNotice {
            home_url: &deps.web_url,
            workspace_name: &school.name,
            child_name: &child,
            url: &url,
            urgent: about.urgent,
            needs_acknowledgement: about.needs_acknowledgement,
            words: &school.words,
            year: (deps.year)(),
        }
        .render();
        let last_attempt = event.attempts >= deps.max_attempts;
        let mut giving_up: Option<String> = None;
        for one in waiting {
            if let Some(why) = &giving_up {
                self.settle(&one.id, None, why).await?;
                continue;
            }
            let Some(to) = one.email.as_deref().filter(|e| !e.is_empty()) else {
                self.settle(&one.id, None, "The recipient has no email address.")
                    .await?;
                continue;
            };
            let message = Message::new(to, page.clone(), Some(format!("message-{}", one.id)));
            match deps.mailer.send(&message).await {
                Ok(sent) => {
                    deps.metrics.mail("sent");
                    self.settle(&one.id, Some(&sent.id), "").await?;
                }
                Err(MailError::Permanent(why)) => {
                    deps.metrics.mail("refused");
                    self.settle(&one.id, None, &why).await?;
                }
                Err(MailError::Transient(why)) if last_attempt => {
                    deps.metrics.mail("refused");
                    self.settle(&one.id, None, &why).await?;
                    giving_up = Some(why);
                }
                Err(MailError::Transient(why)) => {
                    deps.metrics.mail("retry");
                    return Err(JobError::Transient(why));
                }
            }
        }
        Ok(())
    }
}

impl Handler for MessageEmails {
    fn topics(&self) -> &'static [&'static str] {
        &[TOPIC]
    }

    fn handle<'a>(&'a self, event: &'a Leased) -> HandleFuture<'a> {
        Box::pin(self.run(event))
    }
}

/// Announces the messages that still have mail waiting.
///
/// A message already announced and not finished is left alone, and so is one whose announcement
/// was set aside in the last hour, so a message that cannot be mailed does not make a
/// new announcement every few seconds.
#[derive(Debug, Clone, Copy, Default)]
pub struct MessageEmailSweep;

impl Task for MessageEmailSweep {
    fn name(&self) -> &'static str {
        "message-email-sweep"
    }

    fn every(&self) -> Duration {
        Duration::from_secs(15)
    }

    fn run<'a>(&'a self, ctx: &'a Context) -> TaskFuture<'a> {
        Box::pin(ctx.drain(|limit, dry| {
            let pool = ctx.pool.clone();
            async move {
                let waiting = format!(
                    "(select distinct d.message_id from message_delivery d
                       where d.channel = 'email' and d.accepted_at is null and d.failed_at is null
                         and not exists (
                             select 1 from outbox_event e
                              where e.topic = '{TOPIC}' and e.aggregate_id = d.message_id
                                and ((e.delivered_at is null and e.dead_at is null)
                                     or e.dead_at > now() - interval '{COOLING_OFF}'))
                       limit $1) d
                     join conversation_message cm on cm.id = d.message_id
                     join conversation c on c.id = cm.conversation_id"
                );
                if dry {
                    let n: i64 = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
                        "select count(*) from {waiting}"
                    )))
                    .bind(limit)
                    .fetch_one(&pool)
                    .await?;
                    return Ok(u64::try_from(n).unwrap_or(0));
                }
                let made = sqlx::query(sqlx::AssertSqlSafe(format!(
                    "insert into outbox_event (workspace_id, topic, aggregate_type, aggregate_id, payload)
                     select c.workspace_id, '{TOPIC}', 'conversation_message', d.message_id,
                            jsonb_build_object('messageId', d.message_id)
                       from {waiting}"
                )))
                .bind(limit)
                .execute(&pool)
                .await?;
                Ok(made.rows_affected())
            }
        }))
    }
}
