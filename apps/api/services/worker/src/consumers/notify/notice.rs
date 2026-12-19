//! Asking people to confirm a notice they have not confirmed.

use std::{collections::HashSet, sync::Arc};

use domain_operations::mail::{NoticeReminder, link_on};
use jobs::{HandleFuture, Handler, JobError, Leased};
use serde::Deserialize;

use crate::consumers::{
    Deps, db,
    mail::mailing::{Addressee, serve},
    mail::people::{institution, users},
    read,
};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Payload {
    notice_id: String,
    title: String,
    recipients: Vec<Person>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Person {
    user_id: String,
    kind: String,
}

/// `text` as a query value: everything but letters, digits and `-_.~` becomes `%XX`.
fn encoded(text: &str) -> String {
    use std::fmt::Write;
    text.bytes().fold(String::new(), |mut out, byte| {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b'~') {
            out.push(char::from(byte));
        } else {
            let _ = write!(out, "%{byte:02X}");
        }
        out
    })
}

/// One mail to each person who has not confirmed the notice, naming it and leaving its words
/// behind the sign-in. A family goes to the portal; staff go to the notice itself.
pub struct NoticeReminders(Arc<Deps>);

impl NoticeReminders {
    /// A consumer sharing `deps`.
    #[must_use]
    pub const fn new(deps: Arc<Deps>) -> Self {
        Self(deps)
    }

    async fn run(&self, event: &Leased) -> Result<(), JobError> {
        let deps = &*self.0;
        let payload: Payload = read(event)?;
        let ids: Vec<String> = payload
            .recipients
            .iter()
            .map(|p| p.user_id.clone())
            .collect();
        let found = users(&deps.pool, &event.workspace_id, &ids)
            .await
            .map_err(|e| db(&e))?;
        let who: Vec<Addressee> = payload
            .recipients
            .iter()
            .filter_map(|person| {
                found.get(&person.user_id).map(|to| Addressee {
                    key: person.user_id.clone(),
                    to: to.clone(),
                })
            })
            .collect();
        if who.is_empty() {
            return Ok(());
        }
        let Some(school) = institution(&deps.pool, &event.workspace_id)
            .await
            .map_err(|e| db(&e))?
        else {
            return Err(JobError::Permanent("the institution is gone".to_owned()));
        };
        let family = link_on(&deps.web_url, "/portal/notices");
        let staff = link_on(
            &deps.web_url,
            &format!("/notices?open={}", encoded(&payload.notice_id)),
        );
        let year = (deps.year)();
        let families: HashSet<&str> = payload
            .recipients
            .iter()
            .filter(|person| person.kind == "family")
            .map(|person| person.user_id.as_str())
            .collect();
        serve(deps, event, &who, |one| {
            let family_member = families.contains(one.key.as_str());
            NoticeReminder {
                home_url: &deps.web_url,
                workspace_name: &school.name,
                title: &payload.title,
                url: if family_member { &family } else { &staff },
                words: &school.words,
                year,
            }
            .render()
        })
        .await
        .map(|_| ())
    }
}

impl Handler for NoticeReminders {
    fn topics(&self) -> &'static [&'static str] {
        &["notice.reminded"]
    }

    fn handle<'a>(&'a self, event: &'a Leased) -> HandleFuture<'a> {
        Box::pin(self.run(event))
    }
}

#[cfg(test)]
mod tests {
    use super::encoded;

    #[test]
    fn a_query_value_keeps_only_what_a_url_allows() {
        assert_eq!(encoded("n-1_a.b~"), "n-1_a.b~");
        assert_eq!(encoded("a b&c=d/é"), "a%20b%26c%3Dd%2F%C3%A9");
    }
}
