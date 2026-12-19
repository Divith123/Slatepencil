//! Telling the adults responsible for a child, the day the child is marked absent.

use std::{collections::HashMap, sync::Arc};

use domain_core::{names::full_name, text::is_js_space};
use domain_operations::mail::AbsenceNotice;
use jobs::{HandleFuture, Handler, JobError, Leased};
use serde::Deserialize;

use crate::consumers::{
    Deps, db,
    mail::mailing::{Addressee, serve},
    mail::people::{fingerprint, institution},
    read,
};

/// The most children one register may name; a payload past it is not one the API wrote.
const MOST_STUDENTS: usize = 5_000;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Payload {
    date: String,
    student_ids: Vec<String>,
}

/// One notice per address, naming every child of theirs marked absent that day. The institution
/// must still have the notices switched on when the mail goes out.
pub struct AbsenceNotices(Arc<Deps>);

impl AbsenceNotices {
    /// A consumer sharing `deps`.
    #[must_use]
    pub const fn new(deps: Arc<Deps>) -> Self {
        Self(deps)
    }

    async fn run(&self, event: &Leased) -> Result<(), JobError> {
        let deps = &*self.0;
        let payload: Payload = read(event)?;
        if payload.student_ids.is_empty() || payload.student_ids.len() > MOST_STUDENTS {
            return Ok(());
        }
        let Some(school) = institution(&deps.pool, &event.workspace_id)
            .await
            .map_err(|e| db(&e))?
        else {
            return Err(JobError::Permanent("the institution is gone".to_owned()));
        };
        if !school.absence_alerts {
            return Ok(());
        }
        let rows: Vec<(String, String, String)> = sqlx::query_as(
            "select g.email, s.first_name, s.last_name
               from guardian g join student s on s.id = g.student_id
              where s.workspace_id = $1 and g.student_id = any($2)
              order by s.first_name, s.last_name, s.id, g.id",
        )
        .bind(&event.workspace_id)
        .bind(&payload.student_ids)
        .fetch_all(&deps.pool)
        .await
        .map_err(|e| db(&e))?;

        let mut children: HashMap<String, Vec<String>> = HashMap::new();
        for (email, first, last) in rows {
            let address = email.trim_matches(is_js_space);
            if address.is_empty() {
                continue;
            }
            let names = children.entry(address.to_owned()).or_default();
            let name = full_name(&first, Some(&last));
            if !names.contains(&name) {
                names.push(name);
            }
        }
        let mut who: Vec<Addressee> = children
            .keys()
            .map(|address| Addressee {
                key: fingerprint(address),
                to: address.clone(),
            })
            .collect();
        who.sort_by(|a, b| a.to.cmp(&b.to));
        let year = (deps.year)();
        let tally = serve(deps, event, &who, |one| {
            let names = children.get(&one.to).map_or(&[][..], Vec::as_slice);
            AbsenceNotice {
                home_url: &deps.web_url,
                workspace_name: &school.name,
                date: &payload.date,
                names,
                words: &school.words,
                year,
            }
            .render()
        })
        .await?;
        tracing::info!(
            sent = tally.sent,
            refused = tally.refused,
            skipped = tally.skipped,
            "absence notices"
        );
        Ok(())
    }
}

impl Handler for AbsenceNotices {
    fn topics(&self) -> &'static [&'static str] {
        &["attendance.absence-recorded"]
    }

    fn handle<'a>(&'a self, event: &'a Leased) -> HandleFuture<'a> {
        Box::pin(self.run(event))
    }
}
