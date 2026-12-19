//! The kinds of record the roster serves, and what each needs.

use super::{auth::ApiClient, sources::Source};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Resource {
    Orgs,
    Schools,
    AcademicSessions,
    Classes,
    Enrollments,
    Users,
    Students,
    Teachers,
}

impl Resource {
    /// The name in the address.
    pub(super) const fn path(self) -> &'static str {
        match self {
            Self::Orgs => "orgs",
            Self::Schools => "schools",
            Self::AcademicSessions => "academicSessions",
            Self::Classes => "classes",
            Self::Enrollments => "enrollments",
            Self::Users => "users",
            Self::Students => "students",
            Self::Teachers => "teachers",
        }
    }

    /// The key a list is under when it is not the resource's own name.
    pub(super) const fn listed_under(self) -> &'static str {
        match self {
            Self::Schools => "orgs",
            Self::Students | Self::Teachers => "users",
            other => other.path(),
        }
    }

    /// The key a single record is under.
    pub(super) const fn singular(self) -> &'static str {
        match self {
            Self::Orgs | Self::Schools => "org",
            Self::AcademicSessions => "academicSession",
            Self::Classes => "class",
            Self::Enrollments => "enrollment",
            Self::Users | Self::Students | Self::Teachers => "user",
        }
    }

    /// Any one of these scopes lets a key read it.
    pub(super) const fn scopes(self) -> &'static [&'static str] {
        match self {
            Self::Orgs | Self::Schools | Self::AcademicSessions => &["org.read"],
            Self::Classes | Self::Enrollments => &["classes.read"],
            Self::Users => &["students.read", "guardians.read", "staff.read"],
            Self::Students => &["students.read"],
            Self::Teachers => &["staff.read"],
        }
    }

    pub(super) fn sources(self, client: &ApiClient) -> Vec<Source> {
        let has = |scope: &str| client.scopes.iter().any(|s| s == scope);
        match self {
            Self::Orgs | Self::Schools => vec![Source::Organisations],
            Self::AcademicSessions => vec![Source::Years, Source::Periods],
            Self::Classes => vec![Source::Classes],
            Self::Enrollments => vec![Source::Enrollments],
            Self::Students => vec![Source::Students],
            Self::Teachers => vec![Source::Staff { teaching: true }],
            Self::Users => [
                (has("students.read"), Source::Students),
                (has("guardians.read"), Source::Guardians),
                (has("staff.read"), Source::Staff { teaching: false }),
            ]
            .into_iter()
            .filter_map(|(allowed, source)| allowed.then_some(source))
            .collect(),
        }
    }
}
