//! Removing the files of records that were deleted.

use std::sync::Arc;

use jobs::{HandleFuture, Handler, JobError, Leased};
use serde::Deserialize;

use crate::consumers::{Deps, read};
use crate::storage::DeleteError;

/// Keys deleted in one call to the bucket.
const CHUNK: usize = 100;

#[derive(Deserialize)]
struct Payload {
    keys: Vec<String>,
}

/// Whether `key` is a file of `workspace`: under its own folder and with no way out of it.
fn is_theirs(workspace: &str, key: &str) -> bool {
    key.starts_with(&format!("workspaces/{workspace}/"))
        && !key.split('/').any(|part| matches!(part, "" | "." | ".."))
}

/// Takes the files an event names out of the bucket. Only files under the event's own
/// institution's folder (`workspaces/<id>/`) are touched; any other key is left where it is and
/// counted in the log, because a key from another institution's folder is never a file this
/// event may delete. Deleting a file that is already gone is not an error, so running the event
/// twice changes nothing.
pub struct ObjectCleanup(Arc<Deps>);

impl ObjectCleanup {
    /// A consumer sharing `deps`.
    #[must_use]
    pub const fn new(deps: Arc<Deps>) -> Self {
        Self(deps)
    }

    async fn run(&self, event: &Leased) -> Result<(), JobError> {
        let deps = &*self.0;
        let payload: Payload = read(event)?;
        let (mine, others): (Vec<String>, Vec<String>) = payload
            .keys
            .into_iter()
            .partition(|key| is_theirs(&event.workspace_id, key));
        if !others.is_empty() {
            tracing::warn!(
                left = others.len(),
                "keys outside the institution's folder were left in place"
            );
        }
        for keys in mine.chunks(CHUNK) {
            deps.objects
                .delete(keys)
                .await
                .map_err(|error| match error {
                    DeleteError::Transient(why) => JobError::Transient(why),
                    DeleteError::NotConfigured => JobError::Permanent(error.to_string()),
                })?;
        }
        deps.metrics.objects_deleted(mine.len());
        Ok(())
    }
}

impl Handler for ObjectCleanup {
    fn topics(&self) -> &'static [&'static str] {
        &["storage.objects.delete"]
    }

    fn handle<'a>(&'a self, event: &'a Leased) -> HandleFuture<'a> {
        Box::pin(self.run(event))
    }
}

#[cfg(test)]
mod tests {
    use super::is_theirs;

    #[test]
    fn only_a_file_under_the_institutions_own_folder_is_theirs() {
        assert!(is_theirs(
            "w-a",
            "workspaces/w-a/records/student/s1/u-name.pdf"
        ));
        assert!(!is_theirs(
            "w-a",
            "workspaces/w-b/records/student/s1/u-name.pdf"
        ));
        assert!(!is_theirs("w-a", "workspaces/w-a/../w-b/records/x"));
        assert!(!is_theirs("w-a", "workspaces/w-a//x"));
        assert!(!is_theirs("w-a", "workspaces/w-ab/records/x"));
        assert!(!is_theirs("w-a", "avatars/u1/p.png"));
    }
}
