//! The `where` and `order by` of the applicant lists, written to read exactly as the legacy's
//! Drizzle conditions rendered (`applicant-search.ts`, `leads-query.ts`, `applicant-sort.ts`), so
//! `filter_parity.rs` can hold both to the same text and the same bound values.

use domain_institution::admissions::{
    ApplicantSearch, Matches, Order, OrderKey, OwnerQueue, applicant_search, match_terms,
    owner_queue, sources_in, stages_in,
};

use crate::http::like_pattern;

/// A condition and the values it binds, in order.
#[derive(Debug, Default)]
pub(in crate::admissions) struct Filter {
    /// The condition, with `$1` for the first value.
    pub(in crate::admissions) sql: String,
    /// The values, all text.
    pub(in crate::admissions) binds: Vec<String>,
}

impl Filter {
    fn bind(&mut self, value: impl Into<String>) -> String {
        self.binds.push(value.into());
        format!("${}", self.binds.len())
    }
}

fn and(parts: Vec<String>) -> Option<String> {
    match parts.len() {
        0 => None,
        1 => parts.into_iter().next(),
        _ => Some(format!("({})", parts.join(" and "))),
    }
}

fn or(parts: Vec<String>) -> Option<String> {
    match parts.len() {
        0 => None,
        1 => parts.into_iter().next(),
        _ => Some(format!("({})", parts.join(" or "))),
    }
}

fn search_condition(filter: &mut Filter, search: &ApplicantSearch) -> Option<String> {
    let mut parts = Vec::new();
    if let Some(digits) = &search.digits {
        let pattern = filter.bind(like_pattern(digits));
        parts.push(format!("applicant.phone ilike {pattern}"));
    }
    let pattern = like_pattern(&search.text);
    for column in [
        "applicant.first_name",
        "applicant.last_name",
        "applicant.guardian_name",
        "applicant.phone",
        "applicant.email",
        "applicant.first_name || ' ' || applicant.last_name",
    ] {
        let bound = filter.bind(pattern.clone());
        parts.push(format!("{column} ilike {bound}"));
    }
    or(parts)
}

/// What the applicants and leads lists ask for.
#[derive(Debug, Default)]
pub(in crate::admissions) struct Want<'a> {
    /// The search box.
    pub(in crate::admissions) q: Option<&'a str>,
    /// The comma-separated stages.
    pub(in crate::admissions) stage: Option<&'a str>,
    /// The group applied for.
    pub(in crate::admissions) class_id: Option<&'a str>,
    /// The comma-separated sources (leads only).
    pub(in crate::admissions) source: Option<&'a str>,
    /// The owner queue (leads only).
    pub(in crate::admissions) owner: Option<&'a str>,
    /// Whether only the overdue follow-ups are wanted (leads only).
    pub(in crate::admissions) overdue: bool,
}

fn applicant_part(filter: &mut Filter, workspace: &str, want: &Want<'_>) -> Option<String> {
    let mut parts = Vec::new();
    let bound = filter.bind(workspace);
    parts.push(format!("applicant.workspace_id = {bound}"));
    if let Some(search) = applicant_search(want.q)
        && let Some(found) = search_condition(filter, &search)
    {
        parts.push(found);
    }
    let stages = stages_in(want.stage);
    if !stages.is_empty() {
        let bound: Vec<String> = stages.iter().map(|s| filter.bind(*s)).collect();
        parts.push(format!("applicant.stage in ({})", bound.join(", ")));
    }
    let class_id = want
        .class_id
        .unwrap_or_default()
        .trim_matches(domain_core::text::is_js_space);
    if !class_id.is_empty() {
        let bound = filter.bind(class_id);
        parts.push(format!("applicant.class_id = {bound}"));
    }
    and(parts)
}

/// The applicants of a workspace a list asks for: those matching what was typed, at any of the
/// stages given and applying for the group given.
pub(in crate::admissions) fn applicant_filter(workspace: &str, want: &Want<'_>) -> Filter {
    let mut filter = Filter::default();
    filter.sql = applicant_part(&mut filter, workspace, want).unwrap_or_default();
    filter
}

/// Leads with an open follow-up already past its day, on the institution's calendar.
fn overdue_condition(filter: &mut Filter, today: &str) -> String {
    let bound = filter.bind(today);
    format!(
        "exists (
    select 1 from record_task next_up
    where next_up.workspace_id = applicant.workspace_id
      and next_up.target_type = 'applicant'
      and next_up.target_id = applicant.id
      and next_up.status <> 'done'
      and next_up.due_on is not null
      and next_up.due_on < {bound}::date
  )"
    )
}

/// The leads a list asks for: what [`applicant_filter`] keeps, the sources, the owner queue and,
/// when asked, whose follow-up is late.
pub(in crate::admissions) fn lead_filter(
    workspace: &str,
    want: &Want<'_>,
    viewer_member: &str,
    today: &str,
) -> Filter {
    let mut filter = Filter::default();
    let mut parts = Vec::new();
    parts.extend(applicant_part(&mut filter, workspace, want));
    match owner_queue(want.owner) {
        OwnerQueue::Mine => {
            let bound = filter.bind(viewer_member);
            parts.push(format!("applicant.owner_id = {bound}"));
        }
        OwnerQueue::Unassigned => parts.push("applicant.owner_id is null".to_owned()),
        OwnerQueue::Member(id) => {
            let bound = filter.bind(id);
            parts.push(format!("applicant.owner_id = {bound}"));
        }
        OwnerQueue::Everyone => {}
    }
    let sources = sources_in(want.source);
    if !sources.is_empty() {
        let bound: Vec<String> = sources.iter().map(|s| filter.bind(*s)).collect();
        parts.push(format!("applicant.source in ({})", bound.join(", ")));
    }
    if want.overdue {
        parts.push(overdue_condition(&mut filter, today));
    }
    filter.sql = and(parts).unwrap_or_default();
    filter
}

/// What a possible duplicate must share with a new enquiry, within one workspace.
pub(in crate::admissions) fn match_filter(
    workspace: &str,
    phone: Option<&str>,
    email: Option<&str>,
) -> Option<Filter> {
    let Matches { digits, email } = match_terms(phone, email)?;
    let mut filter = Filter::default();
    let scope = filter.bind(workspace);
    let mut shared = Vec::new();
    if let Some(digits) = digits {
        let bound = filter.bind(format!("%{digits}%"));
        shared.push(format!(
            "regexp_replace(applicant.phone, '\\D', '', 'g') like {bound}"
        ));
    }
    if let Some(address) = email {
        let bound = filter.bind(address);
        shared.push(format!("lower(applicant.email) = {bound}"));
    }
    let found = or(shared)?;
    filter.sql = format!("(applicant.workspace_id = {scope} and {found})");
    Some(filter)
}

const STAGE_RANK: &str = "case applicant.stage
  when 'enquiry' then 1 when 'applied' then 2 when 'offered' then 3 when 'accepted' then 4
  when 'enrolled' then 5 when 'declined' then 6 else 7 end";

fn ordered(value: &str, descending: bool) -> String {
    format!(
        "{value} {} nulls last",
        if descending { "desc" } else { "asc" }
    )
}

/// The `order by` of a list, ending with the id so a page is stable.
pub(in crate::admissions) fn applicant_order(order: Order) -> String {
    let Order { key, descending } = order;
    let full_name = [
        ordered("lower(applicant.first_name)", descending),
        ordered("lower(applicant.last_name)", descending),
    ]
    .join(", ");
    let head = match key {
        OrderKey::Name => full_name,
        OrderKey::Stage => format!("{}, {full_name}", ordered(STAGE_RANK, descending)),
        OrderKey::Class => format!(
            "{}, {full_name}",
            ordered("lower(school_class.name)", descending)
        ),
        OrderKey::Source => format!("{}, {full_name}", ordered("applicant.source", descending)),
        OrderKey::Enquired => {
            format!(
                "{}, {full_name}",
                ordered("applicant.enquired_on", descending)
            )
        }
        OrderKey::Applied => format!(
            "{}, {full_name}",
            ordered("applicant.applied_on", descending)
        ),
        OrderKey::Phone => format!(
            "{}, {full_name}",
            ordered("nullif(applicant.phone, '')", descending)
        ),
        OrderKey::Recent => format!(
            "applicant.created_at {}",
            if descending { "desc" } else { "asc" }
        ),
    };
    format!("{head}, applicant.id asc")
}

/// The open follow-up nearest its due day, read in the same query as the list itself.
pub(in crate::admissions) const NEXT_ACTION: &str =
    "(select jsonb_build_object('id', t.id, 'title', t.title, 'dueOn', t.due_on)
       from record_task t
      where t.workspace_id = applicant.workspace_id
        and t.target_type = 'applicant'
        and t.target_id = applicant.id
        and t.status <> 'done'
      order by t.due_on asc nulls last, t.created_at asc
      limit 1)";
